// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/deserializer.cc, src/snapshot/deserializer.h

use crate::imports::stdout;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_NULL_TAG, ExternalPointerTag, NULL_ADDRESS, NULL_EXTERNAL_POINTER_HANDLE,
    WrappedIteratorHeapObject, WrappedIteratorMap, is_managed_external_pointer_type,
};
use crate::include::v8_primitive::ExternalStringResourceBase;
use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{NewWith3T, allocator, default_delete, eq_unique_ptr, shared_ptr, unique_ptr};
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::utility::{exchange_vector, pair};
use crate::lib::vector::{
    VectorBackingStore_2, VectorHeapObjectHandle, VectorU32PairUnresolvedForwardRef,
    VectorU32PairUnresolvedForwardRef_2, VectorUnresolvedForwardRef, VectorUnresolvedForwardRef_2, vector,
};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::api::api;
use crate::src::ast::{ast, modules};
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
use crate::src::base::logging::{
    check_eq, check_le_2, check_with_msg, cmp_eq_impl_8, cmp_le_impl_usize, cmp_lt_impl_lhs, fatal, unreachable,
    v8_fatal,
};
use crate::src::base::strong_alias::{
    HasGuardRegions, InSharedSpace, InitializedFlag, JSDispatchHandle, ResizableFlag, SharedFlag, eq_2,
};
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, CPP_HEAP_POINTER_SLOT_SIZE, EXTERNAL_POINTER_SLOT_SIZE,
    HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, NULL_JS_DISPATCH_HANDLE_STATIC, OBJECT_ALIGNMENT_BITS,
    PtrComprCageBase, SYSTEM_POINTER_SIZE, ScriptEventType, ShouldThrow, TAGGED_SIZE, is_shared_allocation_type,
};
use crate::src::copies::base::logging::{
    cmp_eq_impl_full_maybe_object_slot, cmp_eq_impl_u8_u8, cmp_lt_impl_lhs_u32_u32, cmp_lt_impl_lhs_usize,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, direct_handle_tagged, direct_handle_tagged_local_isolate, handle,
    handle_local_isolate, indirect_handle_with_isolate, indirect_handle_with_isolate_local_isolate,
};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, GetAndIncNextUniqueSfiId, InitDontPublish, StringTable};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::logging::log;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::tracing_flags::GC_STATS;
use crate::src::objects::{string_table, visitors};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::backing_store::{BackingStore, WasmMemoryFlag};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, is_2, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, NativeContext};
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
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_objects::{JSDate, JSReceiver};
use crate::src::objects::map::{BitsEx, ExtendedMap, Map};
use crate::src::objects::maybe_object::cleared_value;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    AsIsolate, CastTraitsBytecodeArray, Object, RehashWithIsolate, VARIABLE_SIZE_SENTINEL, WriteBarrierMode,
    fast_in_read_only_space_or_small_smi_maybe_object,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::off_heap_hash_table::New;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase,
    memset_tagged_slot_base,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalString, ExternalStringResourceWrapper, InternalizedString, SharedStringAccessGuardIfNeeded, String,
};
use crate::src::objects::string_table::{IsMatch, StringTableKey};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::{TaggedImpl, short_print};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{HeapObjectReference, MaybeObject};
use crate::src::objects::visitors::{RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::check::sbxcheck;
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
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;

/// A Deserializer reads a snapshot and reconstructs the Object graph it defines.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer<IsolateT> {
    pub base: SerializerDeserializer,
    /// Cached current isolate.
    pub isolate: *mut IsolateT,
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
    pub fixed_back_refs: [*mut usize; SerializerDeserializer::FIXED_BACKREF_COUNT as usize],
    pub num_fixed_back_refs: u32,
    /// Vector of already allocated JSDispatchTable entries.
    pub js_dispatch_entries: vector<JSDispatchHandle, allocator<JSDispatchHandle>>,
    pub unresolved_forward_refs: vector<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>,
    pub num_unresolved_forward_refs: i32,
    pub trusted_payload: ConstVector<u8>,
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
    pub _of: std::marker::PhantomData<IsolateT>,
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
    pub object: Handle<HeapObject>,
    pub offset: i32,
    pub descr: ReferenceDescriptor<IsolateT>,
    pub _of: std::marker::PhantomData<IsolateT>,
}

impl<IsolateT: Copy> UnresolvedForwardRef<IsolateT> {
    #[inline]
    pub unsafe fn new(object: Handle<HeapObject>, offset: i32, descr: ReferenceDescriptor<IsolateT>) -> Self {
        Self { object, offset, descr, _of: std::marker::PhantomData }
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
    pub _of: std::marker::PhantomData<IsolateT>,
}

impl<IsolateT: Copy> DisableGCStats<IsolateT> {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            original_gc_stats: __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::to_u32(
                &raw const (*GC_STATS.p()).base.base,
            ),
            _of: std::marker::PhantomData,
        };
        atomic::<u32, AtomicBaseTrue<u32>>::assign(GC_STATS.p(), 0);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        atomic::<u32, AtomicBaseTrue<u32>>::assign(GC_STATS.p(), (*this).original_gc_stats);
    }
}

impl<IsolateT: Copy> Deserializer<IsolateT> {
    #[inline]
    pub unsafe fn has_untrusted_section(trust_level: SnapshotTrustLevel) -> bool {
        !matches!(trust_level, SnapshotTrustLevel::Trusted)
    }

    /// Add an object to back an attached reference. The order to add objects must
    /// mirror the order they are added in the serializer.
    #[inline]
    pub unsafe fn add_attached_object(this: *mut Self, attached_object: DirectHandle<HeapObject>) {
        DirectHandleVector::<HeapObject>::push_back(&raw mut (*this).attached_objects, attached_object);
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut IsolateT { (*this).isolate }

    #[inline]
    pub unsafe fn main_thread_isolate(this: *const Self) -> *mut Isolate
    where
        IsolateT: AsIsolate,
    {
        <IsolateT as AsIsolate>::as_isolate((*this).isolate)
    }

    #[inline]
    pub unsafe fn source(this: *mut Self) -> *mut SnapshotByteSource { &raw mut (*this).source }

    #[inline]
    pub unsafe fn new_instruction_stream_objects(this: *const Self) -> ConstVector<DirectHandle<InstructionStream>> {
        ConstVector::<DirectHandle<InstructionStream>>::with_data(
            DirectHandleVector::<InstructionStream>::data(&raw const (*this).new_instruction_stream_objects),
            DirectHandleVector::<InstructionStream>::size(&raw const (*this).new_instruction_stream_objects),
        )
    }

    #[inline]
    pub unsafe fn new_maps(this: *const Self) -> ConstVector<DirectHandle<Map>> {
        ConstVector::<DirectHandle<Map>>::with_data(
            DirectHandleVector::<Map>::data(&raw const (*this).new_maps),
            DirectHandleVector::<Map>::size(&raw const (*this).new_maps),
        )
    }

    #[inline]
    pub unsafe fn accessor_infos(this: *const Self) -> ConstVector<DirectHandle<AccessorInfo>> {
        ConstVector::<DirectHandle<AccessorInfo>>::with_data(
            DirectHandleVector::<AccessorInfo>::data(&raw const (*this).accessor_infos),
            DirectHandleVector::<AccessorInfo>::size(&raw const (*this).accessor_infos),
        )
    }

    #[inline]
    pub unsafe fn interceptor_infos(this: *const Self) -> ConstVector<DirectHandle<InterceptorInfo>> {
        ConstVector::<DirectHandle<InterceptorInfo>>::with_data(
            DirectHandleVector::<InterceptorInfo>::data(&raw const (*this).interceptor_infos),
            DirectHandleVector::<InterceptorInfo>::size(&raw const (*this).interceptor_infos),
        )
    }

    #[inline]
    pub unsafe fn function_template_infos(this: *const Self) -> ConstVector<DirectHandle<FunctionTemplateInfo>> {
        ConstVector::<DirectHandle<FunctionTemplateInfo>>::with_data(
            DirectHandleVector::<FunctionTemplateInfo>::data(&raw const (*this).function_template_infos),
            DirectHandleVector::<FunctionTemplateInfo>::size(&raw const (*this).function_template_infos),
        )
    }

    #[inline]
    pub unsafe fn new_scripts(this: *const Self) -> ConstVector<DirectHandle<Script>> {
        ConstVector::<DirectHandle<Script>>::with_data(
            DirectHandleVector::<Script>::data(&raw const (*this).new_scripts),
            DirectHandleVector::<Script>::size(&raw const (*this).new_scripts),
        )
    }

    #[inline]
    pub unsafe fn new_exposed_trusted_objects(this: *const Self) -> ConstVector<DirectHandle<ExposedTrustedObject>> {
        ConstVector::<DirectHandle<ExposedTrustedObject>>::with_data(
            DirectHandleVector::<ExposedTrustedObject>::data(&raw const (*this).new_exposed_trusted_objects),
            DirectHandleVector::<ExposedTrustedObject>::size(&raw const (*this).new_exposed_trusted_objects),
        )
    }

    #[inline]
    pub unsafe fn backing_store(this: *mut Self, i: usize) -> shared_ptr<BackingStore> {
        <shared_ptr<BackingStore>>::new_copy(*VectorBackingStore_2::index_mut(&raw mut (*this).backing_stores, i))
    }

    #[inline]
    pub unsafe fn deserializing_user_code(this: *const Self) -> bool { (*this).deserializing_user_code }

    #[inline]
    pub unsafe fn should_rehash(this: *const Self) -> bool { (*this).should_rehash }

    #[inline]
    pub unsafe fn push_object_to_rehash(this: *mut Self, object: DirectHandle<HeapObject>) {
        DirectHandleVector::<HeapObject>::push_back(&raw mut (*this).to_rehash, object);
    }

    #[inline(always)]
    pub unsafe fn in_untrusted_section(this: *const Self) -> bool
    where
        Self: InTrustedSection,
    {
        !<Self as InTrustedSection>::in_trusted_section(this)
    }

    pub unsafe fn write_heap_pointer<SlotAccessor: Copy>(
        this: *mut Self,
        mut slot_accessor: SlotAccessor,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
    {
        if descr.is_trusted_pointer {
            <SlotAccessor as WriteTrustedPointerTo>::write_trusted_pointer_to(&raw mut slot_accessor, heap_object, mode)
        } else {
            <SlotAccessor as WriteHeapObject>::write(&raw mut slot_accessor, heap_object, descr.type_, 0, mode)
        }
    }

    pub unsafe fn write_heap_pointer_direct_handle<SlotAccessor: Copy>(
        this: *mut Self,
        mut slot_accessor: SlotAccessor,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        if descr.is_trusted_pointer {
            <SlotAccessor as WriteTrustedPointerTo>::write_trusted_pointer_to(
                &raw mut slot_accessor,
                heap_object.deref_heap_object(),
                mode,
            )
        } else if descr.is_protected_pointer {
            <SlotAccessor as WriteProtectedPointerTo>::write_protected_pointer_to(
                &raw mut slot_accessor,
                trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(
                    heap_object.deref_heap_object(),
                ),
                mode,
            )
        } else {
            <SlotAccessor as WriteHeapObjectDirectHandle>::write(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    #[inline]
    pub unsafe fn write_external_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        mut dest: ExternalPointerSlot,
        value: usize,
        tag: ExternalPointerTag,
    ) -> i32
    where
        IsolateT: AsIsolate,
    {
        let mut managed_resource: *mut ManagedResource = std::ptr::null_mut::<ManagedResource>();
        let mut owning_table: *mut ExternalPointerTable = std::ptr::null_mut::<ExternalPointerTable>();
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
            managed_resource = value as *mut ManagedResource;
            owning_table = (*managed_resource).owning_table;
            original_handle = (*managed_resource).ept_entry;
            (*managed_resource).owning_table = std::ptr::null_mut::<ExternalPointerTable>();
            (*managed_resource).ept_entry = NULL_EXTERNAL_POINTER_HANDLE;
        }
        if tag == EXTERNAL_POINTER_NULL_TAG && value == NULL_ADDRESS {
            ExternalPointerSlot::init_lazily_initialized(&raw mut dest);
        } else {
            ExternalPointerSlot::init(
                &raw mut dest,
                IsolateForSandbox::new::<Isolate>(Self::main_thread_isolate(this)),
                host,
                value,
                tag,
            );
        }
        if !managed_resource.is_null() {
            (*managed_resource).owning_table = owning_table;
            (*managed_resource).ept_entry = original_handle;
        }
        // ExternalPointers can only be written into HeapObject fields, therefore they
        // cover (EXTERNAL_POINTER_SLOT_SIZE / TAGGED_SIZE) slots.
        EXTERNAL_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn rehash(this: *mut Self)
    where
        SwissNameDictionary: RehashWithIsolate<IsolateT>,
        IsolateT: AsIsolate,
    {
        let mut begin = DirectHandleVector::<HeapObject>::begin(&raw mut (*this).to_rehash);
        let end = DirectHandleVector::<HeapObject>::end(&raw mut (*this).to_rehash);
        while !WrappedIteratorHeapObject::eq(&raw const begin, &raw const end) {
            let item = *begin.deref();
            HeapObject::rehash_based_on_map::<IsolateT>(item.arrow().arrow_heap_object().arrow(), Self::isolate(this));
            WrappedIteratorHeapObject::inc(&raw mut begin);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This is called on the roots.  It is the driver of the deserialization
    /// process.  It is also called on the body of each function.
    pub unsafe fn visit_root_pointers<T: Copy>(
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
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForRootSlots>
            + ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>
            + ReadTrustedExternalRef<SlotAccessorForRootSlots>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        Self::read_data::<T>(
            this,
            FullMaybeObjectSlot::from_full_object_slot(start.base),
            FullMaybeObjectSlot::from_full_object_slot(end.base),
        );
    }

    pub unsafe fn synchronize(this: *mut Self, tag: SyncTag) {
        let _cmp = cmp_eq_impl_u8_u8(SYNCHRONIZE_EXPECTED, SnapshotByteSource::get(&raw mut (*this).source));
        rt::check!(_cmp, v8_fatal, c"expected == source_.Get()");
        if V8_FLAGS.trace_deserialization.to_bool() {
            let name: *const i8 = match tag {
                SyncTag::Bootstrapper => c"(Bootstrapper)".as_ptr(),
                SyncTag::Builtins => c"(Builtins)".as_ptr(),
                SyncTag::ClientHeap => c"(Client heap)".as_ptr(),
                SyncTag::CodeFlusher => c"(Code flusher)".as_ptr(),
                SyncTag::CompilationCache => c"(Compilation cache)".as_ptr(),
                SyncTag::Debug => c"(Debugger)".as_ptr(),
                SyncTag::Extensions => c"(Extensions)".as_ptr(),
                SyncTag::EternalHandles => c"(Eternal handles)".as_ptr(),
                SyncTag::ExternalStringsTable => c"(External strings)".as_ptr(),
                SyncTag::GlobalHandles => c"(Global handles)".as_ptr(),
                SyncTag::HandleScope => c"(Handle scope)".as_ptr(),
                SyncTag::IdentityMap => c"(Identity map)".as_ptr(),
                SyncTag::MicroTasks => c"(Micro tasks)".as_ptr(),
                SyncTag::ReadOnlyRootList => c"(Read-only roots)".as_ptr(),
                SyncTag::Relocatable => c"(Relocatable)".as_ptr(),
                SyncTag::RetainMaps => c"(Retain maps)".as_ptr(),
                SyncTag::SharedHeapObjectCache => c"(Shareable object cache)".as_ptr(),
                SyncTag::SmiRootList => c"(Smi roots)".as_ptr(),
                SyncTag::StackRoots => c"(Stack roots)".as_ptr(),
                SyncTag::StartupObjectCache => c"(Startup object cache)".as_ptr(),
                SyncTag::StringTable => c"(Internalized strings)".as_ptr(),
                SyncTag::StrongRootList => c"(Strong root list)".as_ptr(),
                SyncTag::StrongRoots => c"(Strong roots)".as_ptr(),
                SyncTag::ThreadManager => c"(Thread manager)".as_ptr(),
                SyncTag::TracedHandles => c"(Traced handles)".as_ptr(),
                SyncTag::WeakRoots => c"(Weak roots)".as_ptr(),
                SyncTag::WriteBarrier => c"(Write barrier)".as_ptr(),
                _ => c"(!unknown!)".as_ptr(),
            };
            print_f(c"Synchronize %d %s\n".as_ptr(), rt::va!(tag as i32, name));
        }
    }

    pub unsafe fn deserialize_deferred_objects(this: *mut Self)
    where
        Self: ReadObject,
    {
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"-- Deferred objects\n".as_ptr(), rt::va!());
        }
        let mut code = SnapshotByteSource::get(&raw mut (*this).source);
        while code != SerializerDeserializer::SYNCHRONIZE {
            let space =
                BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::decode(code);
            <Self as ReadObject>::read_object(this, space);
            code = SnapshotByteSource::get(&raw mut (*this).source);
        }
    }

    pub unsafe fn deserialize_fixed_trusted_section(this: *mut Self) {
        // The trusted section starts with the external references that the untrusted
        // section refers to by index.
        let mut table = SnapshotByteSource::new((*this).trusted_payload);
        let count = SnapshotByteSource::get_uint30(&raw mut table);
        ConstVector::<u8>::add_assign(&raw mut (*this).trusted_payload, SnapshotByteSource::position(&raw const table));
        let entries =
            span::<DiscriminatedUnionExternalReferenceKind, *const DiscriminatedUnionExternalReferenceKind>::with_first(
                (*this).trusted_payload.begin() as *const DiscriminatedUnionExternalReferenceKind,
                count as usize,
            );
        ConstVector::<u8>::add_assign(&raw mut (*this).trusted_payload, entries.size_bytes());
        vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::assign_first::<__wrap_iter<*const DiscriminatedUnionExternalReferenceKind>, *const DiscriminatedUnionExternalReferenceKind, *const DiscriminatedUnionExternalReferenceKind>(&raw mut (*this).external_references, entries.begin(), entries.end());
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::resize_with_x(
            &raw mut (*this).trusted_dispatch_handles,
            count as usize,
            NULL_JS_DISPATCH_HANDLE_STATIC.p(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// For code caches. The untrusted section has the root and is read first.
    pub unsafe fn deserialize_untrusted_section<T: Copy>(this: *mut Self) -> DirectHandle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + Allocate
            + PostProcessNewJsReceiver
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject> + modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        Self::deserialize_fixed_trusted_section(this);
        let result = Self::read_object::<T>(this);
        Self::deserialize_deferred_objects(this);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn deserialize_trusted_section<T: Copy, const N: u8>(this: *mut Self)
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + Allocate
            + PostProcessNewJsReceiver
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject> + modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        DirectHandleVector<HeapObject>: api::New<*mut IsolateT, IsolateT>,
    {
        while SnapshotByteSource::peek(&raw const (*this).source) != SerializerDeserializer::SYNCHRONIZE {
            Self::read_object::<T>(this);
            Self::deserialize_deferred_objects(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"-- Trusted section\n".as_ptr(), rt::va!());
        }
        SnapshotByteSource::reset(&raw mut (*this).source, (*this).trusted_payload);
        (*this).section = N;
        {
            rt::temp!(t, VectorHeapObjectHandle);
            rt::temp!(t_2, VectorHeapObjectHandle);
            exchange_vector::<Handle<HeapObject>>(t_2.p(), &raw mut (*this).back_refs, {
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
            DirectHandleVector::<HeapObject>::push_back(&raw mut trusted_exports, Self::read_object::<T>(this));
        }
        let mut begin = vector::<
            pair<u32, UnresolvedForwardRef<IsolateT>>,
            allocator<pair<u32, UnresolvedForwardRef<IsolateT>>>,
        >::begin_mut(&raw mut (*this).trusted_export_refs);
        let end = vector::<
            pair<u32, UnresolvedForwardRef<IsolateT>>,
            allocator<pair<u32, UnresolvedForwardRef<IsolateT>>>,
        >::end_mut(&raw mut (*this).trusted_export_refs);
        while !eq_wrap_iter::<pair<u32, UnresolvedForwardRef<IsolateT>>>(begin, end) {
            let parts = begin.deref() as *const pair<u32, UnresolvedForwardRef<IsolateT>>;
            let index = &raw const (*parts).first;
            let ref_ = &raw const (*parts).second;
            Self::write_heap_pointer::<SlotAccessorForHeapObject>(
                this,
                SlotAccessorForHeapObject::for_slot_offset((*ref_).object, (*ref_).offset),
                (*DirectHandleVector::<HeapObject>::index_mut(&raw mut trusted_exports, *index as usize))
                    .deref_heap_object(),
                (*ref_).descr,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            __wrap_iter::<*mut pair<u32, UnresolvedForwardRef<IsolateT>>>::inc(&raw mut begin);
        }
    }

    pub unsafe fn log_new_map_events<T: Copy>(this: *mut Self)
    where
        T: MapCreate + MapDetails,
        IsolateT: V8FileLogger<T>,
    {
        if !V8_FLAGS.log_maps.to_bool() {
            return;
        }
        let mut begin = DirectHandleVector::<Map>::begin(&raw mut (*this).new_maps);
        let end = DirectHandleVector::<Map>::end(&raw mut (*this).new_maps);
        while !WrappedIteratorMap::eq(&raw const begin, &raw const end) {
            let map = *begin.deref();
            if V8_FLAGS.log.to_bool() {
                <T as MapCreate>::map_create(
                    <IsolateT as V8FileLogger<T>>::v8_file_logger(Self::isolate(this)),
                    map.deref(),
                );
            }
            if V8_FLAGS.log.to_bool() {
                <T as MapDetails>::map_details(
                    <IsolateT as V8FileLogger<T>>::v8_file_logger(Self::isolate(this)),
                    map.deref(),
                );
            }
            WrappedIteratorMap::inc(&raw mut begin);
        }
    }

    pub unsafe fn log_script_events<T: Copy>(this: *mut Self, script: Tagged<Script>)
    where
        T: ScriptEvent + ScriptDetails,
        IsolateT: V8FileLogger<T>,
    {
        if V8_FLAGS.log.to_bool() {
            <T as ScriptEvent>::script_event(
                <IsolateT as V8FileLogger<T>>::v8_file_logger(Self::isolate(this)),
                ScriptEventType::Deserialize,
                Script::id(script.arrow()),
            );
        }
        if V8_FLAGS.log.to_bool() {
            <T as ScriptDetails>::script_details(
                <IsolateT as V8FileLogger<T>>::v8_file_logger(Self::isolate(this)),
                script,
            );
        }
    }

    /// Special handling for serialized code like hooking up internalized strings.
    pub unsafe fn post_process_new_object<T: Copy>(
        this: *mut Self,
        map: DirectHandle<Map>,
        mut obj: Handle<HeapObject>,
        space: SnapshotSpace,
    ) where
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        IsolateT: StringTable + AsIsolate + GetAndIncNextUniqueSfiId + V8FileLogger<T>,
        String: MakeThin<IsolateT>,
        Self: PostProcessNewJsReceiver,
        T: ScriptEvent + ScriptDetails,
    {
        let raw_map = map.deref();
        let instance_type = Map::instance_type(raw_map.arrow());
        let raw_obj = obj.deref_heap_object();
        if Self::should_rehash(this) {
            if is_string(instance_type) {
                // Uninitialize hash field as we need to recompute the hash.
                let string = cast::<TaggedHeapObject, Tagged<String>, String, HeapObject>(raw_obj);
                Name::set_raw_hash_field(string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
                // Rehash strings before read-only space is sealed. Strings outside
                // read-only space are rehashed lazily. (e.g. when rehashing dictionaries)
                if matches!(space, SnapshotSpace::ReadOnlyHeap) {
                    Self::push_object_to_rehash(this, DirectHandle::<HeapObject>::from_handle(obj));
                }
            } else if HeapObject::needs_rehashing_with_instance_type(raw_obj.arrow(), instance_type) {
                Self::push_object_to_rehash(this, DirectHandle::<HeapObject>::from_handle(obj));
            }
            if Self::deserializing_user_code(this) {
                if is_internalized_string(instance_type) {
                    // Canonicalize the internalized string. If it already exists in the
                    // string table, set the string to point to the existing one and patch
                    // the deserialized string handle to point to the existing one.
                    // TODO(leszeks): This handle patching is ugly, consider adding an
                    // explicit internalized string bytecode. Also, the new thin string
                    // should be dead, try immediately freeing it.
                    let string = DirectHandle::<InternalizedString>::from_handle(cast::<
                        Handle<HeapObject>,
                        Handle<InternalizedString>,
                        InternalizedString,
                        HeapObject,
                    >(obj));
                    rt::local!(
                        StringTableInsertionKey,
                        key = <StringTableInsertionKey as Construct<IsolateT>>::construct(
                            Self::isolate(this),
                            string,
                            DeserializingUserCodeOption::IsDeserializingUserCode
                        )
                    );
                    let result = string_table::StringTable::lookup_key_string_table_insertion_key::<IsolateT>(
                        <IsolateT as StringTable>::string_table(Self::isolate(this)),
                        Self::isolate(this),
                        key,
                    )
                    .deref();
                    if result.base.base.ne(raw_obj.base) {
                        <String as MakeThin<IsolateT>>::make_thin(
                            cast::<TaggedHeapObject, Tagged<String>, String, HeapObject>(raw_obj).arrow(),
                            Self::isolate(this),
                            result,
                        );
                        // Mutate the given object handle so that the backreference entry is
                        // also updated.
                        Handle::<HeapObject>::patch_value_heap_object(&raw mut obj, result.base);
                    }
                    return;
                } else if is_script(instance_type) {
                    DirectHandleVector::<Script>::push_back(
                        &raw mut (*this).new_scripts,
                        DirectHandle::<Script>::from_handle(cast::<
                            Handle<HeapObject>,
                            Handle<Script>,
                            Script,
                            HeapObject,
                        >(obj)),
                    );
                } else {
                    // We dont defer ByteArray because JSTypedArray needs the base_pointer
                    // ByteArray immediately if it's on heap.
                }
            }
        }
        if is_instruction_stream(instance_type) {
            // We flush all code pages after deserializing the startup snapshot.
            // Hence we only remember each individual code object when deserializing
            // user code.
            if Self::deserializing_user_code(this) {
                DirectHandleVector::<InstructionStream>::push_back(
                    &raw mut (*this).new_instruction_stream_objects,
                    DirectHandle::<InstructionStream>::from_handle(trusted_cast::<
                        Handle<HeapObject>,
                        Handle<InstructionStream>,
                        InstructionStream,
                        HeapObject,
                    >(obj)),
                );
            }
        } else if is_code(instance_type) {
            let code = trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(raw_obj);
            if !Code::has_instruction_stream(code.arrow()) {
                Code::set_instruction_start_for_off_heap_builtin(
                    code.arrow(),
                    IsolateForSandbox::new::<Isolate>(Self::main_thread_isolate(this)),
                    EmbeddedData::instruction_start_of(
                        &EmbeddedData::from_blob_with_isolate(Self::main_thread_isolate(this)),
                        Code::builtin_id(code.arrow()),
                    ),
                );
            } else {
                Code::update_instruction_start(
                    code.arrow(),
                    IsolateForSandbox::new::<Isolate>(Self::main_thread_isolate(this)),
                    Code::instruction_stream(code.arrow()),
                );
            }
        } else if is_shared_function_info(instance_type) {
            let sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(raw_obj);
            // Reset the id to avoid collisions - it must be unique in this isolate.
            SharedFunctionInfo::set_unique_id(
                sfi.arrow(),
                <IsolateT as GetAndIncNextUniqueSfiId>::get_and_inc_next_unique_sfi_id(Self::isolate(this)) as i32,
            );
        } else if is_map(instance_type) {
            if V8_FLAGS.log_maps.to_bool() {
                // Keep track of all seen Maps to log them later since they might be only
                // partially initialized at this point.
                DirectHandleVector::<Map>::push_back(
                    &raw mut (*this).new_maps,
                    DirectHandle::<Map>::from_handle(cast::<Handle<HeapObject>, Handle<Map>, Map, HeapObject>(obj)),
                );
            }
        } else if is_accessor_info(instance_type) {
            DirectHandleVector::<AccessorInfo>::push_back(
                &raw mut (*this).accessor_infos,
                DirectHandle::<AccessorInfo>::from_handle(cast::<
                    Handle<HeapObject>,
                    Handle<AccessorInfo>,
                    AccessorInfo,
                    HeapObject,
                >(obj)),
            );
        } else if is_interceptor_info(instance_type) {
            DirectHandleVector::<InterceptorInfo>::push_back(
                &raw mut (*this).interceptor_infos,
                DirectHandle::<InterceptorInfo>::from_handle(cast::<
                    Handle<HeapObject>,
                    Handle<InterceptorInfo>,
                    InterceptorInfo,
                    HeapObject,
                >(obj)),
            );
        } else if is_function_template_info(instance_type) {
            DirectHandleVector::<FunctionTemplateInfo>::push_back(
                &raw mut (*this).function_template_infos,
                DirectHandle::<FunctionTemplateInfo>::from_handle(cast::<
                    Handle<HeapObject>,
                    Handle<FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                    HeapObject,
                >(obj)),
            );
        } else if is_external_string(instance_type) {
            post_process_external_string(
                cast::<TaggedHeapObject, Tagged<ExternalString>, ExternalString, HeapObject>(raw_obj),
                Self::main_thread_isolate(this),
            );
        } else if is_js_receiver(instance_type) {
            // post_process_new_js_receiver may trigger GC.
            <Self as PostProcessNewJsReceiver>::post_process_new_js_receiver(
                this,
                raw_map,
                DirectHandle::<JSReceiver>::from_handle(cast::<
                    Handle<HeapObject>,
                    Handle<JSReceiver>,
                    JSReceiver,
                    HeapObject,
                >(obj)),
                instance_type,
                space,
            );
            return;
        } else if is_native_context(instance_type) {
            let context = cast::<TaggedHeapObject, Tagged<NativeContext>, NativeContext, HeapObject>(raw_obj);
            NativeContext::init_microtask_queue(
                context.arrow(),
                IsolateForPointerCompression::new(Self::main_thread_isolate(this)),
                std::ptr::null_mut::<MicrotaskQueue>(),
            );
            Heap::add_to_weak_native_context_list(
                Isolate::heap_mut(Self::main_thread_isolate(this)),
                <Tagged<Context>>::from_tagged::<NativeContext>(context),
            );
        } else if is_script(instance_type) {
            Self::log_script_events::<T>(
                this,
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(obj.deref_heap_object()),
            );
        }
    }

    pub unsafe fn get_and_reset_next_reference_descriptor(this: *mut Self) -> ReferenceDescriptor<IsolateT> {
        let mut desc = rt::room::<ReferenceDescriptor<IsolateT>>();
        desc.type_ = if (*this).next_reference_is_weak {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        (*this).next_reference_is_weak = false;
        desc.is_trusted_pointer = (*this).next_reference_is_trusted_pointer;
        (*this).next_reference_is_trusted_pointer = false;
        desc.is_protected_pointer = (*this).next_reference_is_protected_pointer;
        (*this).next_reference_is_protected_pointer = false;
        desc
    }

    /// This returns the address of an object that has been described in the
    /// snapshot by object vector index.
    pub unsafe fn get_back_referenced_object(this: *mut Self) -> Handle<HeapObject> {
        Self::get_back_referenced_object_with_index(this, SnapshotByteSource::get_uint30(&raw mut (*this).source))
    }

    pub unsafe fn get_back_referenced_object_with_index(this: *mut Self, index: u32) -> Handle<HeapObject> {
        let obj = *VectorHeapObjectHandle::index_mut(&raw mut (*this).back_refs, index as usize);
        // We don't allow ThinStrings in backreferences -- if internalization produces
        // a thin string, then it should also update the backref handle.
        obj
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_object<T: Copy>(this: *mut Self) -> DirectHandle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + Allocate
            + PostProcessNewJsReceiver
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject> + modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut ret_ = DirectHandle::<HeapObject>::new();
        check_eq!(
            Self::read_single_bytecode_data::<SlotAccessorForHandle<IsolateT>, T>(
                this,
                SnapshotByteSource::get(&raw mut (*this).source),
                SlotAccessorForHandle::<IsolateT>::new(&raw mut ret_, Self::isolate(this))
            ),
            1,
            c"ReadSingleBytecodeData( source_.Get(), SlotAccessorForHandle<IsolateT>(&ret, isolate())) == 1"
        );
        ret_
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_meta_map<T: Copy>(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewJsReceiver
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        IsolateT: StringTable + AsIsolate + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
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
        HeapObject::set_map_after_allocation::<IsolateT>(
            raw_obj.arrow(),
            (*this).isolate,
            unchecked_cast_heap_object::<Tagged<Map>>(raw_obj),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        memset_tagged_slot_base::<CompressedObjectSlot>(
            HeapObject::raw_field(raw_obj.arrow(), TAGGED_SIZE).base,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::uninitialized_deserialization_value(),
            ),
            (size_in_tagged - 1) as usize,
        );
        let obj = <TaggedHeapObject as modules::Handle<IsolateT, HeapObject>>::handle(raw_obj, Self::isolate(this));
        VectorHeapObjectHandle::push_back_copy(&raw mut (*this).back_refs, obj);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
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
        Self::read_data_heap_object::<T>(this, obj, 1, size_in_tagged as i32);
        Self::post_process_new_object::<T>(
            this,
            DirectHandle::<Map>::from_handle(cast::<Handle<HeapObject>, Handle<Map>, Map, HeapObject>(obj)),
            obj,
            space,
        );
        obj
    }

    pub unsafe fn read_repeated_root<SlotGetter: Copy>(
        this: *mut Self,
        mut slot_accessor: SlotGetter,
        repeat_count: i32,
    ) -> i32
    where
        IsolateT: Root,
        SlotGetter: WriteHeapObject,
    {
        check_le_2!(2, repeat_count, c"2 <= repeat_count");
        let id = SnapshotByteSource::get(&raw mut (*this).source);
        let root_index = RootIndex::from_raw(id as u16);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%s".as_ptr(), rt::va!(RootsTable::name(root_index)));
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(<IsolateT as Root>::root(
            Self::isolate(this),
            root_index,
        ));
        for i in 0..repeat_count {
            <SlotGetter as WriteHeapObject>::write(
                &raw mut slot_accessor,
                heap_object,
                HeapObjectReferenceType::STRONG,
                i,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }

    // clang-format on

    #[cfg(not(feature = "libv8.so"))]
    /// Fills in a heap object's data from start to end (exclusive). Start and end
    /// are slot indices within the object.
    pub unsafe fn read_data_heap_object<T: Copy>(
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
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut current = start_slot_index;
        while current < end_slot_index {
            let data = SnapshotByteSource::get(&raw mut (*this).source);
            current = current.wrapping_add(Self::read_single_bytecode_data::<SlotAccessorForHeapObject, T>(
                this,
                data,
                SlotAccessorForHeapObject::for_slot_index(object, current),
            ));
        }
        check_eq!(current, end_slot_index, c"current == end_slot_index");
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Fills in a contiguous range of full object slots (e.g. root pointers) from
    /// start to end (exclusive).
    pub unsafe fn read_data<T: Copy>(this: *mut Self, start: FullMaybeObjectSlot, end: FullMaybeObjectSlot)
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForRootSlots>
            + ReadRootArray<SlotAccessorForRootSlots>
            + Allocate
            + PostProcessNewJsReceiver
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForRootSlots>
            + ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>
            + ReadTrustedExternalRef<SlotAccessorForRootSlots>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut current = start;
        while current.base.lt(end.base) {
            let data = SnapshotByteSource::get(&raw mut (*this).source);
            SlotBase::<FullMaybeObjectSlot, usize, 8>::add_assign::<{ SLOT_DATA_SIZE_USIZE }>(
                &raw mut current.base,
                Self::read_single_bytecode_data::<SlotAccessorForRootSlots, T>(
                    this,
                    data,
                    SlotAccessorForRootSlots::new(current),
                ) as u32,
            );
        }
        let _cmp = cmp_eq_impl_full_maybe_object_slot(current, end);
        rt::check!(_cmp, v8_fatal, c"current == end");
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Helper for read_data which reads the given bytecode and fills in some heap
    /// data into the given slot. May fill in zero or multiple slots, so it returns
    /// the number of slots filled.
    pub unsafe fn read_single_bytecode_data<SlotAccessor: Copy, T: Copy>(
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
            + ReadExtendedMapBitfieldEx<SlotAccessor>
            + ReadExternalReference<SlotAccessor>
            + ReadRawExternalReference<SlotAccessor>
            + ReadRegisterPendingForwardRef<SlotAccessor>
            + ReadResolvePendingForwardRef<SlotAccessor>
            + ReadVariableRawData<SlotAccessor>
            + ReadApiReference<SlotAccessor>
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessor>
            + ReadInitializeSelfTrustedPointer<SlotAccessor>
            + ReadAllocateJsDispatchEntry<SlotAccessor>
            + ReadJsDispatchEntry<SlotAccessor>
            + ReadTrustedExportRef<SlotAccessor>
            + ReadTrustedExternalRef<SlotAccessor>
            + ReadFixedRawData<SlotAccessor>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        SlotAccessor:
            WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle + WriteHeapObject + Write,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::read_new_object::<SlotAccessor>(this, data, slot_accessor),
            SerializerDeserializer::BACKREF => return Self::read_backref::<SlotAccessor>(this, data, slot_accessor),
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
                return Self::read_new_meta_map::<SlotAccessor, T>(this, data, slot_accessor);
            }
            SerializerDeserializer::EXTENDED_MAP_BIT_FIELD_EX => {
                return <Self as ReadExtendedMapBitfieldEx<SlotAccessor>>::read_extended_map_bitfield_ex(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE | SerializerDeserializer::EXTERNAL_REFERENCE => {
                return <Self as ReadExternalReference<SlotAccessor>>::read_external_reference(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE => {
                return <Self as ReadRawExternalReference<SlotAccessor>>::read_raw_external_reference(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::ATTACHED_REFERENCE => {
                return Self::read_attached_reference::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::NOP => return 0,
            SerializerDeserializer::REGISTER_PENDING_FORWARD_REF => {
                return <Self as ReadRegisterPendingForwardRef<SlotAccessor>>::read_register_pending_forward_ref(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::RESOLVE_PENDING_FORWARD_REF => {
                return <Self as ReadResolvePendingForwardRef<SlotAccessor>>::read_resolve_pending_forward_ref(
                    this,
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
                return <Self as ReadApiReference<SlotAccessor>>::read_api_reference(this, data, slot_accessor);
            }
            SerializerDeserializer::EXTERNAL_STRING_RESOURCE => {
                return Self::read_external_string_resource::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::CLEARED_WEAK_REFERENCE => {
                return Self::read_cleared_weak_reference::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::WEAK_PREFIX => {
                return Self::read_weak_prefix::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::TRUSTED_POINTER_PREFIX => {
                return Self::read_trusted_pointer_prefix::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::INITIALIZE_SELF_TRUSTED_POINTER => {
                return <Self as ReadInitializeSelfTrustedPointer<SlotAccessor>>::read_initialize_self_trusted_pointer(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::ALLOCATE_JS_DISPATCH_ENTRY => {
                return <Self as ReadAllocateJsDispatchEntry<SlotAccessor>>::read_allocate_js_dispatch_entry(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::JS_DISPATCH_ENTRY => {
                return <Self as ReadJsDispatchEntry<SlotAccessor>>::read_js_dispatch_entry(this, data, slot_accessor);
            }
            SerializerDeserializer::PROTECTED_POINTER_PREFIX => {
                return Self::read_protected_pointer_prefix::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::TRUSTED_EXPORT_REF => {
                return <Self as ReadTrustedExportRef<SlotAccessor>>::read_trusted_export_ref(this, data, slot_accessor);
            }
            SerializerDeserializer::UNTRUSTED_REF => {
                return Self::read_untrusted_ref::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::TRUSTED_EXTERNAL_REF => {
                return <Self as ReadTrustedExternalRef<SlotAccessor>>::read_trusted_external_ref(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::REGISTER_FIXED_BACKREF => {
                return Self::read_register_fixed_backref::<SlotAccessor>(this, data, slot_accessor);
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
                return Self::read_fixed_backref::<SlotAccessor>(this, data, slot_accessor);
            }
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        unreachable!()
    }

    pub unsafe fn read_new_object<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: ReadObject,
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        let space = BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::decode(data);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), snapshot_space_name(space)),
            );
            (*this).depth = (*this).depth.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::get_and_reset_next_reference_descriptor(this);
        let heap_object = DirectHandle::<HeapObject>::from_handle(<Self as ReadObject>::read_object(this, space));
        if V8_FLAGS.trace_deserialization.to_bool() {
            (*this).depth = (*this).depth.wrapping_sub(1);
        }
        Self::write_heap_pointer_direct_handle::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            descr,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_backref<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let heap_object =
            DirectHandle::<HeapObject>::from_handle(Self::get_back_referenced_object_with_index(this, index));
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
            // Don't print the backref object, since it might still be being
            // initialized.
            // TODO(leszeks): Have some sort of initialization marker on backrefs to
            // allow them to be printed when valid.
        }
        Self::write_heap_pointer_direct_handle::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_register_fixed_backref<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let heap_object = Self::get_back_referenced_object_with_index(this, index);
        let _cmp = cmp_lt_impl_lhs::<u32>((*this).num_fixed_back_refs, SerializerDeserializer::FIXED_BACKREF_COUNT);
        rt::check!(_cmp, v8_fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v = (*this).num_fixed_back_refs;
        (*this).num_fixed_back_refs = v.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs as *mut *mut usize).offset(v as isize) = heap_object.base.location();
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
        }
        Self::write_heap_pointer_direct_handle::<SlotAccessor>(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::from_handle(heap_object),
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_startup_object_cache<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        IsolateT: AsIsolate,
        SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
    {
        let cache_index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(*vector::<
            TaggedObject,
            allocator<TaggedObject>,
        >::at_mut(
            Isolate::startup_object_cache(Self::main_thread_isolate(this)),
            cache_index as usize,
        ));
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), cache_index));
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(heap_object.base, *stdout.p());
            print_f(c"\n".as_ptr(), rt::va!());
        }
        Self::write_heap_pointer::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_shared_heap_object_cache<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        IsolateT: AsIsolate,
        SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
    {
        let cache_index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(*vector::<
            TaggedObject,
            allocator<TaggedObject>,
        >::at_mut(
            Isolate::shared_heap_object_cache(Self::main_thread_isolate(this)),
            cache_index as usize,
        ));
        Self::write_heap_pointer::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_new_meta_map<SlotAccessor: Copy, T: Copy>(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessor,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewJsReceiver
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        IsolateT: StringTable + AsIsolate + GetAndIncNextUniqueSfiId + V8FileLogger<T> + Root,
        String: MakeThin<IsolateT>,
        T: ScriptEvent + ScriptDetails,
        SlotAccessor: WriteHeapObjectDirectHandle,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let space: SnapshotSpace = if data == SerializerDeserializer::NEW_CONTEXTLESS_META_MAP {
            SnapshotSpace::ReadOnlyHeap
        } else {
            SnapshotSpace::Old
        };
        let heap_object = DirectHandle::<HeapObject>::from_handle(Self::read_meta_map::<T>(this, space));
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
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

    pub unsafe fn read_external_reference(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let address = Self::read_external_reference_case(this);
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_external_reference_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let address = Self::read_external_reference_case(this);
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_external_reference_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let address = Self::read_external_reference_case(this);
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_raw_external_reference(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::copy_raw(
            &raw mut (*this).source,
            &raw mut address as *mut rt::c_void,
            SYSTEM_POINTER_SIZE as usize,
        );
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_raw_external_reference_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::copy_raw(
            &raw mut (*this).source,
            &raw mut address as *mut rt::c_void,
            SYSTEM_POINTER_SIZE as usize,
        );
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_raw_external_reference_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::copy_raw(
            &raw mut (*this).source,
            &raw mut address as *mut rt::c_void,
            SYSTEM_POINTER_SIZE as usize,
        );
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_attached_reference<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let heap_object =
            *DirectHandleVector::<HeapObject>::index_mut(&raw mut (*this).attached_objects, index as usize);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
                heap_object.deref_heap_object().base,
                *stdout.p(),
            );
            print_f(c"\n".as_ptr(), rt::va!());
        }
        Self::write_heap_pointer_direct_handle::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_register_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = Self::get_and_reset_next_reference_descriptor(this);
        vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::emplace_back_5::<
            Handle<HeapObject>,
            i32,
            ReferenceDescriptor<IsolateT>,
        >(&raw mut (*this).unresolved_forward_refs, slot_accessor.object(), slot_accessor.offset(), descr);
        (*this).num_unresolved_forward_refs = (*this).num_unresolved_forward_refs.wrapping_add(1);
        1
    }

    pub unsafe fn read_register_pending_forward_ref_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = Self::get_and_reset_next_reference_descriptor(this);
        vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::emplace_back_5::<
            Handle<HeapObject>,
            i32,
            ReferenceDescriptor<IsolateT>,
        >(&raw mut (*this).unresolved_forward_refs, slot_accessor.object(), slot_accessor.offset(), descr);
        (*this).num_unresolved_forward_refs = (*this).num_unresolved_forward_refs.wrapping_add(1);
        1
    }

    pub unsafe fn read_register_pending_forward_ref_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = Self::get_and_reset_next_reference_descriptor(this);
        vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::emplace_back_5::<
            Handle<HeapObject>,
            i32,
            ReferenceDescriptor<IsolateT>,
        >(&raw mut (*this).unresolved_forward_refs, slot_accessor.object(), slot_accessor.offset(), descr);
        (*this).num_unresolved_forward_refs = (*this).num_unresolved_forward_refs.wrapping_add(1);
        1
    }

    pub unsafe fn read_resolve_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        let obj = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let forward_ref =
            vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::index_mut(
                &raw mut (*this).unresolved_forward_refs,
                index as usize,
            );
        let slot = SlotAccessorForHeapObject::for_slot_offset((*forward_ref).object, (*forward_ref).offset);
        Self::write_heap_pointer_direct_handle::<SlotAccessorForHeapObject>(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs = (*this).num_unresolved_forward_refs.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::clear(
                &raw mut (*this).unresolved_forward_refs,
            );
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn read_resolve_pending_forward_ref_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        let obj = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let forward_ref =
            vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::index_mut(
                &raw mut (*this).unresolved_forward_refs,
                index as usize,
            );
        let slot = SlotAccessorForHeapObject::for_slot_offset((*forward_ref).object, (*forward_ref).offset);
        Self::write_heap_pointer_direct_handle::<SlotAccessorForHeapObject>(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs = (*this).num_unresolved_forward_refs.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::clear(
                &raw mut (*this).unresolved_forward_refs,
            );
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn read_resolve_pending_forward_ref_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        let obj = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let forward_ref =
            vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::index_mut(
                &raw mut (*this).unresolved_forward_refs,
                index as usize,
            );
        let slot = SlotAccessorForHeapObject::for_slot_offset((*forward_ref).object, (*forward_ref).offset);
        Self::write_heap_pointer_direct_handle::<SlotAccessorForHeapObject>(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs = (*this).num_unresolved_forward_refs.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            vector::<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>::clear(
                &raw mut (*this).unresolved_forward_refs,
            );
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn read_variable_raw_data(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
        let size_in_tagged = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                print_f(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        TAGGED_SIZE / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source) as *const u32).offset(i as isize)
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::copy_slots_u32(
            &raw mut (*this).source,
            slot_accessor.slot().base.location(),
            size_in_tagged,
        );
        size_in_tagged as i32
    }

    pub unsafe fn read_variable_raw_data_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
        let size_in_tagged = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                print_f(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        TAGGED_SIZE / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source) as *const u32).offset(i as isize)
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::copy_slots_u32(
            &raw mut (*this).source,
            slot_accessor.slot().base.location(),
            size_in_tagged,
        );
        size_in_tagged as i32
    }

    pub unsafe fn read_variable_raw_data_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
        let size_in_tagged = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                print_f(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        TAGGED_SIZE / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source) as *const u32).offset(i as isize)
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::copy_slots(&raw mut (*this).source, slot_accessor.slot().base.location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn read_variable_repeat_root<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        IsolateT: Root,
        SlotAccessor: WriteHeapObject,
    {
        let repeats = VariableRepeatRootCount::decode(SnapshotByteSource::get_uint30(&raw mut (*this).source) as i32);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sVariableRepeat [%u] : ".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::read_repeated_root::<SlotAccessor>(this, slot_accessor, repeats);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn read_off_heap_backing_store<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        IsolateT: AsIsolate,
    {
        let byte_length = SnapshotByteSource::get_uint32(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), byte_length));
        }
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::new());
        if data == SerializerDeserializer::OFF_HEAP_BACKING_STORE {
            unique_ptr::<BackingStore, default_delete<BackingStore>>::assign_move_unique_ptr(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::allocate(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    SharedFlag::new(false),
                    InitializedFlag::new(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::get_uint32(&raw mut (*this).source);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            JSArrayBuffer::get_resizable_backing_store_page_configuration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                ShouldThrow::DontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            unique_ptr::<BackingStore, default_delete<BackingStore>>::assign_move_unique_ptr(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::try_allocate_and_partially_commit_memory(
                    Self::main_thread_isolate(this),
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
            );
        }
        rt::check!(
            !eq_unique_ptr::<BackingStore, default_delete<BackingStore>>(
                backing_store,
                std::ptr::null_mut::<rt::c_void>()
            ),
            v8_fatal,
            c"(backing_store) != nullptr"
        );
        let _cmp = cmp_le_impl_usize(
            SnapshotByteSource::position(&raw const (*this).source).wrapping_add(byte_length as usize),
            SnapshotByteSource::length(&raw const (*this).source),
        );
        rt::check!(_cmp, v8_fatal, c"source_.position() + byte_length <= source_.length()");
        SnapshotByteSource::copy_raw(
            &raw mut (*this).source,
            BackingStore::buffer_start(backing_store.arrow()),
            byte_length as usize,
        );
        VectorBackingStore_2::push_back(
            &raw mut (*this).backing_stores,
            &mut rt::scoped(<shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store)).0,
        );
        0
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_api_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let address = Self::get_api_reference_address(this, SnapshotByteSource::get_uint30(&raw mut (*this).source));
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_API_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_api_reference_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let address = Self::get_api_reference_address(this, SnapshotByteSource::get_uint30(&raw mut (*this).source));
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_API_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_api_reference_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection,
        IsolateT: AsIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let address = Self::get_api_reference_address(this, SnapshotByteSource::get_uint30(&raw mut (*this).source));
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_API_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_external_string_resource<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        Self: InTrustedSection + WriteExternalStringResource<SlotAccessor>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let reference_id = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        <Self as WriteExternalStringResource<SlotAccessor>>::write_external_string_resource(
            this,
            slot_accessor,
            reference_id,
        )
    }

    pub unsafe fn read_cleared_weak_reference<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessor,
    ) -> i32
    where
        SlotAccessor: Write,
    {
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr()));
        }
        <SlotAccessor as Write>::write(&raw mut slot_accessor, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(cleared_value()), 0, WriteBarrierMode::SKIP_WRITE_BARRIER)
    }

    pub unsafe fn read_weak_prefix<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr()));
        }
        // We shouldn't have two weak prefixes in a row.
        // We shouldn't have weak refs without a current object.
        (*this).next_reference_is_weak = true;
        0
    }

    pub unsafe fn read_trusted_pointer_prefix<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32 {
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr()));
        }
        // We shouldn't have two indirect pointer prefixes in a row.
        // We shouldn't have a indirect pointer prefix without a current object.
        (*this).next_reference_is_trusted_pointer = true;
        0
    }

    pub unsafe fn read_initialize_self_trusted_pointer(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        Self: InTrustedSection,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let host = trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(
            slot_accessor.object().deref_heap_object(),
        );
        <ExposedTrustedObject as InitDontPublish<IsolateT>>::init_dont_publish(host.arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects,
            DirectHandle::<ExposedTrustedObject>::from_handle(trusted_cast::<
                Handle<HeapObject>,
                Handle<ExposedTrustedObject>,
                ExposedTrustedObject,
                HeapObject,
            >(slot_accessor.object())),
        );
        1
    }

    pub unsafe fn read_initialize_self_trusted_pointer_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let host = trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(
            slot_accessor.object().deref_heap_object(),
        );
        <ExposedTrustedObject as InitDontPublish<IsolateT>>::init_dont_publish(host.arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects,
            DirectHandle::<ExposedTrustedObject>::from_handle(trusted_cast::<
                Handle<HeapObject>,
                Handle<ExposedTrustedObject>,
                ExposedTrustedObject,
                HeapObject,
            >(slot_accessor.object())),
        );
        1
    }

    pub unsafe fn read_initialize_self_trusted_pointer_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let host = trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(
            slot_accessor.object().deref_heap_object(),
        );
        <ExposedTrustedObject as InitDontPublish<IsolateT>>::init_dont_publish(host.arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects,
            DirectHandle::<ExposedTrustedObject>::from_handle(trusted_cast::<
                Handle<HeapObject>,
                Handle<ExposedTrustedObject>,
                ExposedTrustedObject,
                HeapObject,
            >(slot_accessor.object())),
        );
        1
    }

    pub unsafe fn read_js_dispatch_entry(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let entry_id = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
            &raw mut (*this).js_dispatch_entries,
            entry_id as usize,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_js_dispatch_entry_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let entry_id = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
            &raw mut (*this).js_dispatch_entries,
            entry_id as usize,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_js_dispatch_entry_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let entry_id = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
            &raw mut (*this).js_dispatch_entries,
            entry_id as usize,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_protected_pointer_prefix<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(this), c"InTrustedSection()");
        // We shouldn't have two protected pointer prefixes in a row.
        // We shouldn't have a protected pointer prefix without a current object.
        (*this).next_reference_is_protected_pointer = true;
        0
    }

    pub unsafe fn read_trusted_export_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::get_and_reset_next_reference_descriptor(this);
        vector::<pair<u32, UnresolvedForwardRef<IsolateT>>, allocator<pair<u32, UnresolvedForwardRef<IsolateT>>>>::emplace_back::<u32, *mut UnresolvedForwardRef<IsolateT>, *mut u32, UnresolvedForwardRef<IsolateT>>(&raw mut (*this).trusted_export_refs, index, &mut UnresolvedForwardRef::<IsolateT>::new(slot_accessor.object(), slot_accessor.offset(), descr));
        1
    }

    pub unsafe fn read_trusted_export_ref_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::get_and_reset_next_reference_descriptor(this);
        vector::<pair<u32, UnresolvedForwardRef<IsolateT>>, allocator<pair<u32, UnresolvedForwardRef<IsolateT>>>>::emplace_back::<u32, *mut UnresolvedForwardRef<IsolateT>, *mut u32, UnresolvedForwardRef<IsolateT>>(&raw mut (*this).trusted_export_refs, index, &mut UnresolvedForwardRef::<IsolateT>::new(slot_accessor.object(), slot_accessor.offset(), descr));
        1
    }

    pub unsafe fn read_trusted_export_ref_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::get_and_reset_next_reference_descriptor(this);
        vector::<pair<u32, UnresolvedForwardRef<IsolateT>>, allocator<pair<u32, UnresolvedForwardRef<IsolateT>>>>::emplace_back::<u32, *mut UnresolvedForwardRef<IsolateT>, *mut u32, UnresolvedForwardRef<IsolateT>>(&raw mut (*this).trusted_export_refs, index, &mut UnresolvedForwardRef::<IsolateT>::new(slot_accessor.object(), slot_accessor.offset(), descr));
        1
    }

    pub unsafe fn read_untrusted_ref<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
        }
        Self::write_heap_pointer::<SlotAccessor>(
            this,
            slot_accessor,
            (*VectorHeapObjectHandle::index_mut(&raw mut (*this).untrusted_back_refs, index as usize))
                .deref_heap_object(),
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_root_array_constants<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessor,
    ) -> i32
    where
        IsolateT: Root,
        SlotAccessor: WriteHeapObject,
    {
        // First ROOT_ARRAY_CONSTANTS_COUNT roots are guaranteed to be in
        // the old space.
        let root_index =
            BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::decode(data);
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(<IsolateT as Root>::root(
            Self::isolate(this),
            root_index,
        ));
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sRootArrayConstants [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType = if (*this).next_reference_is_weak {
            HeapObjectReferenceType::WEAK
        } else {
            HeapObjectReferenceType::STRONG
        };
        (*this).next_reference_is_weak = false;
        <SlotAccessor as WriteHeapObject>::write(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_fixed_raw_data(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times TAGGED_SIZE.
        let size_in_tagged =
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::decode(data) as u32;
        let size_in_slots = size_in_tagged;
        // FIXED_RAW_DATA can have TAGGED_SIZE != TSlot::kSlotDataSize when
        // serializing Smi roots in pointer-compressed builds. In this case, the
        // size in bytes is unconditionally the (full) slot size.
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                print_f(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        TAGGED_SIZE / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source) as *const u32).offset(i as isize)
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::copy_slots_u32(
            &raw mut (*this).source,
            slot_accessor.slot().base.location(),
            size_in_slots,
        );
        size_in_slots as i32
    }

    pub unsafe fn read_fixed_raw_data_slot_accessor_for_heap_object(
        this: *mut Self,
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
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                print_f(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        TAGGED_SIZE / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source) as *const u32).offset(i as isize)
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::copy_slots_u32(
            &raw mut (*this).source,
            slot_accessor.slot().base.location(),
            size_in_slots,
        );
        size_in_slots as i32
    }

    pub unsafe fn read_fixed_raw_data_slot_accessor_for_root_slots(
        this: *mut Self,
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
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                print_f(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        TAGGED_SIZE / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source) as *const u32).offset(i as isize)
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::copy_slots(&raw mut (*this).source, slot_accessor.slot().base.location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn read_extended_map_bitfield_ex(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::get(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase::<CompressedMaybeObjectSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
            &mut slot_accessor.slot().base,
            1,
        )
        .base
        .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, BitsEx::from_u8(bit_field_ex));
        0
    }

    pub unsafe fn read_extended_map_bitfield_ex_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::get(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase::<CompressedMaybeObjectSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
            &mut slot_accessor.slot().base,
            1,
        )
        .base
        .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, BitsEx::from_u8(bit_field_ex));
        0
    }

    pub unsafe fn read_extended_map_bitfield_ex_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::get(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase::<FullMaybeObjectSlot, usize, 8>::sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(
            &mut slot_accessor.slot().base,
            1,
        )
        .base
        .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, BitsEx::from_u8(bit_field_ex));
        0
    }

    pub unsafe fn read_fixed_repeat_root<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        IsolateT: Root,
        SlotAccessor: WriteHeapObject,
    {
        let repeats = <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_REPEAT_ROOT }, 2, 17>>::decode(data);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::read_repeated_root::<SlotAccessor>(this, slot_accessor, repeats);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn read_fixed_backref<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        let index =
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_BACKREF }, 0, 127>>::decode_fixed_backref(data)
                as u32;
        let _cmp = cmp_lt_impl_lhs_u32_u32(index, (*this).num_fixed_back_refs);
        rt::check!(_cmp, v8_fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle::<HeapObject>::with_location(
            *(&raw mut (*this).fixed_back_refs as *mut *mut usize).offset(index as isize),
        );
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth, rt::EMPTY.as_ptr(), index));
        }
        Self::write_heap_pointer_direct_handle::<SlotAccessor>(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::from_handle(heap_object),
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    /// A helper function for read_data for reading external references.
    #[inline]
    pub unsafe fn read_external_reference_case(this: *mut Self) -> usize
    where
        IsolateT: AsIsolate,
    {
        let reference_id = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        ExternalReferenceTable::address(
            Isolate::external_reference_table(Self::main_thread_isolate(this)),
            reference_id,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_api_reference_address(this: *mut Self, reference_id: u32) -> usize
    where
        IsolateT: AsIsolate,
    {
        if !Isolate::api_external_references(Self::main_thread_isolate(this)).is_null() {
            return *Isolate::api_external_references(Self::main_thread_isolate(this)).offset(reference_id as isize)
                as usize;
        }
        rt::fn_address(no_external_references_callback as unsafe fn())
    }

    /// A helper function for reading external pointer tags.
    pub unsafe fn read_external_pointer_tag(this: *mut Self) -> ExternalPointerTag {
        SnapshotByteSource::get_uint30(&raw mut (*this).source) as ExternalPointerTag
    }
}

impl Deserializer<Isolate> {
    /// Bytecodes that could corrupt memory outside the sandbox are only allowed in
    /// the trusted and the combined section.
    #[inline(always)]
    pub unsafe fn in_trusted_section(this: *const Self) -> bool {
        ((*this).section & deserializer_section_isolate::TRUSTED) != 0
    }

    /// Create a deserializer from a snapshot byte source.
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        untrusted_payload: ConstVector<u8>,
        trusted_payload: ConstVector<u8>,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: SnapshotTrustLevel,
    ) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = rt::table!(DESERIALIZER_ISOLATE_VTABLE);
        (*this).isolate = isolate;
        (*this).attached_objects = DirectHandleVector::<HeapObject>::new(isolate);
        (*this).source = SnapshotByteSource::new(untrusted_payload);
        (*this).magic_number = magic_number;
        (*this).new_maps = DirectHandleVector::<Map>::new(isolate);
        (*this).new_instruction_stream_objects = DirectHandleVector::<InstructionStream>::new(isolate);
        (*this).accessor_infos = DirectHandleVector::<AccessorInfo>::new(isolate);
        (*this).interceptor_infos = DirectHandleVector::<InterceptorInfo>::new(isolate);
        (*this).function_template_infos = DirectHandleVector::<FunctionTemplateInfo>::new(isolate);
        (*this).new_scripts = DirectHandleVector::<Script>::new(isolate);
        (*this).new_exposed_trusted_objects = DirectHandleVector::<ExposedTrustedObject>::new(isolate);
        (*this).backing_stores = VectorBackingStore_2::new();
        (*this).back_refs = VectorHeapObjectHandle::new();
        (*this).num_fixed_back_refs = 0;
        (*this).js_dispatch_entries = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        (*this).unresolved_forward_refs = VectorUnresolvedForwardRef::new();
        (*this).num_unresolved_forward_refs = 0;
        (*this).trusted_payload = trusted_payload;
        (*this).external_references =
            vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::new(
            );
        (*this).trusted_dispatch_handles = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        (*this).untrusted_back_refs = VectorHeapObjectHandle::new();
        (*this).trusted_export_refs = VectorU32PairUnresolvedForwardRef::new();
        (*this).section = if Self::has_untrusted_section(trust_level) {
            deserializer_section_isolate::UNTRUSTED
        } else {
            deserializer_section_isolate::COMBINED
        };
        (*this).deserializing_user_code = deserializing_user_code;
        (*this).next_reference_is_weak = false;
        (*this).next_reference_is_trusted_pointer = false;
        (*this).next_reference_is_protected_pointer = false;
        (*this).should_rehash = (V8_FLAGS.rehash_snapshot.to_bool() && can_rehash) || deserializing_user_code;
        (*this).to_rehash = DirectHandleVector::<HeapObject>::new(isolate);
        (*this).no_gc_stats = DisableGCStats::<Isolate>::new();
        (*this).depth = 0;
        Isolate::register_deserializer_started(isolate);
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // EMPTY_BACKING_STORE_REF_SENTINEL) in a deserialized object requiring fix-up.
        VectorBackingStore_2::push_back(
            &raw mut (*this).backing_stores,
            &mut rt::scoped(<shared_ptr<BackingStore>>::new()).0,
        );
        VectorHeapObjectHandle::reserve(&raw mut (*this).back_refs, 2048);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::reserve(&raw mut (*this).js_dispatch_entries, 512);
        let _cmp = cmp_eq_impl_8((*this).magic_number, SerializedData::MAGIC_NUMBER);
        rt::check!(_cmp, v8_fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(DESERIALIZER_ISOLATE_VTABLE);
        Isolate::register_deserializer_finished((*this).isolate);
        DisableGCStats::<Isolate>::destroy(&raw mut (*this).no_gc_stats);
        DirectHandleVector::<HeapObject>::destroy(&raw mut (*this).to_rehash);
        VectorU32PairUnresolvedForwardRef::destroy(&raw mut (*this).trusted_export_refs);
        VectorHeapObjectHandle::destroy(&raw mut (*this).untrusted_back_refs);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::destroy(&raw mut (*this).trusted_dispatch_handles);
        vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::destroy(
            &raw mut (*this).external_references,
        );
        VectorUnresolvedForwardRef::destroy(&raw mut (*this).unresolved_forward_refs);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::destroy(&raw mut (*this).js_dispatch_entries);
        VectorHeapObjectHandle::destroy(&raw mut (*this).back_refs);
        VectorBackingStore_2::destroy_2(&raw mut (*this).backing_stores);
        DirectHandleVector::<ExposedTrustedObject>::destroy(&raw mut (*this).new_exposed_trusted_objects);
        DirectHandleVector::<Script>::destroy(&raw mut (*this).new_scripts);
        DirectHandleVector::<FunctionTemplateInfo>::destroy(&raw mut (*this).function_template_infos);
        DirectHandleVector::<InterceptorInfo>::destroy(&raw mut (*this).interceptor_infos);
        DirectHandleVector::<AccessorInfo>::destroy(&raw mut (*this).accessor_infos);
        DirectHandleVector::<InstructionStream>::destroy(&raw mut (*this).new_instruction_stream_objects);
        DirectHandleVector::<Map>::destroy(&raw mut (*this).new_maps);
        DirectHandleVector::<HeapObject>::destroy(&raw mut (*this).attached_objects);
        SerializerDeserializer::destroy(this as *mut SerializerDeserializer);
    }

    pub unsafe fn post_process_exposed_trusted_objects(this: *mut Self) {
        rt::object!(
            zone =
                Zone::construct(Isolate::allocator(Self::isolate(this)), c"PostProcessExposedTrustedObjects".as_ptr())
        );
        let range = Self::new_exposed_trusted_objects(this);
        for obj in rt::values(range.begin(), range.end()) {
            if is_2::<ExposedTrustedObject, TaggedHeapObject, BytecodeArray, CastTraitsBytecodeArray, ()>(obj.deref()) {
                let bytecode = trusted_cast::<
                    DirectHandle<ExposedTrustedObject>,
                    DirectHandle<BytecodeArray>,
                    BytecodeArray,
                    ExposedTrustedObject,
                >(obj);
                BytecodeVerifier::verify(
                    IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
                    indirect_handle_with_isolate::<BytecodeArray>(bytecode, Self::isolate(this)),
                    zone,
                );
            } else {
                ExposedTrustedObject::publish(obj.arrow().arrow().arrow(), Self::isolate(this));
            }
        }
    }

    /// Should be called only on the main thread (not thread safe).
    pub unsafe fn post_process_new_js_receiver(
        this: *mut Self,
        map: Tagged<Map>,
        obj: DirectHandle<JSReceiver>,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        if is_js_data_view(instance_type) || is_js_rab_gsab_data_view(instance_type) {
            let data_view = cast::<
                Tagged<JSReceiver>,
                Tagged<JSDataViewOrRabGsabDataView>,
                JSDataViewOrRabGsabDataView,
                JSReceiver,
            >(obj.deref());
            let buffer = cast::<Tagged<JSArrayBuffer>, Tagged<JSArrayBuffer>, JSArrayBuffer, JSArrayBuffer>(
                JSArrayBufferView::buffer(data_view.arrow() as *const JSArrayBufferView),
            );
            if JSArrayBuffer::was_detached(buffer.arrow()) {
                // Directly set the data pointer to point to the empty_backing_store_buffer.
                // Otherwise, we might end up setting it to empty_backing_store_buffer() +
                // byte_offset() which would result in an invalid pointer.
                JSDataViewOrRabGsabDataView::set_data_pointer(
                    data_view.arrow(),
                    Self::main_thread_isolate(this),
                    empty_backing_store_buffer(),
                );
            } else {
                let backing_store = JSArrayBuffer::backing_store(buffer.arrow());
                JSDataViewOrRabGsabDataView::set_data_pointer(
                    data_view.arrow(),
                    Self::main_thread_isolate(this),
                    (backing_store as *mut u8)
                        .add(JSArrayBufferView::byte_offset(data_view.arrow() as *const JSArrayBufferView))
                        as *mut rt::c_void,
                );
            }
        } else if is_js_typed_array(instance_type) {
            let typed_array = cast::<Tagged<JSReceiver>, Tagged<JSTypedArray>, JSTypedArray, JSReceiver>(obj.deref());
            let store_index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
            // Note: ByteArray objects must not be deferred s.t. they are
            // available here for is_on_heap(). See also: can_be_deferred.
            // Fixup typed array pointers.
            if JSTypedArray::is_on_heap(typed_array.arrow()) {
                JSTypedArray::init_on_heap_data_ptr_after_deserialization(
                    typed_array.arrow(),
                    Self::main_thread_isolate(this),
                );
            } else {
                rt::scoped!(shared_ptr<BackingStore>, bs = Self::backing_store(this, store_index as usize));
                if bs.to_bool() && !BackingStore::buffer_start(bs.arrow()).is_null() {
                    JSTypedArray::set_off_heap_data_ptr(
                        typed_array.arrow(),
                        Self::main_thread_isolate(this),
                        BackingStore::buffer_start(bs.arrow()),
                        JSArrayBufferView::byte_offset(typed_array.arrow() as *const JSArrayBufferView),
                    );
                } else {
                    // Directly set the data pointer to point to the
                    // empty_backing_store_buffer. Otherwise, we might end up setting it to
                    // empty_backing_store_buffer() + byte_offset() which would result in an
                    // invalid pointer.
                    JSTypedArray::set_off_heap_data_ptr(
                        typed_array.arrow(),
                        Self::main_thread_isolate(this),
                        empty_backing_store_buffer(),
                        0,
                    );
                }
            }
        } else if is_js_array_buffer(instance_type) {
            let buffer = cast::<Tagged<JSReceiver>, Tagged<JSArrayBuffer>, JSArrayBuffer, JSReceiver>(obj.deref());
            let store_index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
            JSArrayBuffer::init_extension(buffer.arrow());
            if store_index == SerializerDeserializer::EMPTY_BACKING_STORE_REF_SENTINEL {
                JSArrayBuffer::set_backing_store(
                    buffer.arrow(),
                    Self::main_thread_isolate(this),
                    empty_backing_store_buffer(),
                );
            } else {
                rt::scoped!(shared_ptr<BackingStore>, bs = Self::backing_store(this, store_index as usize));
                let shared: SharedFlag =
                    if bs.to_bool() { BackingStore::is_shared(bs.arrow()) } else { SharedFlag::new(false) };
                let resizable: ResizableFlag =
                    if bs.to_bool() { BackingStore::is_resizable_by_js(bs.arrow()) } else { ResizableFlag::new(false) };
                JSArrayBuffer::setup(
                    buffer.arrow(),
                    shared,
                    resizable,
                    <shared_ptr<BackingStore>>::new_copy(bs),
                    Self::main_thread_isolate(this),
                    JSArrayBuffer::views(buffer.arrow()),
                );
            }
        } else if is_js_date(instance_type) {
            JSDate::update_fields_after_deserialization(
                cast::<Tagged<JSReceiver>, Tagged<JSDate>, JSDate, JSReceiver>(obj.deref()).arrow(),
                Self::main_thread_isolate(this),
            );
        }
    }

    pub unsafe fn read_object_with_space(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject> {
        // The map can't be a forward ref. If you want the map to be a forward ref,
        // then you're probably serializing the meta-map, in which case you want to
        // use the kNewContextlessMetaMap/kNewContextfulMetaMap bytecode.
        let map = cast::<DirectHandle<HeapObject>, DirectHandle<Map>, Map, HeapObject>(Self::read_object::<
            log::V8FileLogger,
        >(this));
        // Fixed-size objects don't serialize their size, see serialize_prologue.
        let instance_size_in_words = Map::instance_size_in_words(map.arrow().arrow().arrow());
        let size_in_tagged: u32 = if instance_size_in_words == VARIABLE_SIZE_SENTINEL {
            SnapshotByteSource::get_uint30(&raw mut (*this).source)
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes = size_in_tagged.wrapping_mul(TAGGED_SIZE as u32);
        let mut allocation = space_to_allocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::SHARED_STRING_TABLE.to_bool() {
            let instance_type = Map::instance_type(map.arrow().arrow().arrow());
            if is_internalized_string(instance_type) || String::is_in_place_internalizable_instance_type(instance_type)
            {
                allocation = FactoryBase::<Factory>::refine_allocation_type_for_in_place_internalizable_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    allocation,
                    map.deref(),
                );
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
        let raw_obj = Self::allocate(
            this,
            allocation,
            size_in_bytes,
            HeapObject::required_alignment_in_shared_space(in_shared_space, map.deref()),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            raw_obj.arrow(),
            (*this).isolate,
            map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        memset_tagged_slot_base::<CompressedObjectSlot>(
            HeapObject::raw_field(raw_obj.arrow(), TAGGED_SIZE).base,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::uninitialized_deserialization_value(),
            ),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if is_shared_function_info_heap_object(raw_obj) {
            SharedFunctionInfo::set_age(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(raw_obj).arrow(),
                0,
            );
        } else if is_ephemeron_hash_table(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::visit_ephemeron_hash_table.
            let table = cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(raw_obj);
            memset_tagged_slot_base::<CompressedObjectSlot>(HeapObject::raw_field(cast::<Tagged<EphemeronHashTable>, TaggedHeapObject, HeapObject, EphemeronHashTable>(table).arrow(), *ELEMENTS_START_OFFSET_STATIC.p()).base, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_read_only::<Undefined>(ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value()), (size_in_bytes.wrapping_sub(*ELEMENTS_START_OFFSET_STATIC.p() as u32) / TAGGED_SIZE as u32) as usize);
        }
        let obj = handle::<TaggedHeapObject, HeapObject>(raw_obj, Self::isolate(this));
        VectorHeapObjectHandle::push_back_copy(&raw mut (*this).back_refs, obj);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"   %*s(set obj backref %u)\n".as_ptr(),
                rt::va!(
                    (*this).depth,
                    rt::EMPTY.as_ptr(),
                    VectorHeapObjectHandle::size(&raw const (*this).back_refs).wrapping_sub(1) as i32
                ),
            );
        }
        Self::read_data_heap_object::<log::V8FileLogger>(this, obj, 1, size_in_tagged as i32);
        Self::post_process_new_object::<log::V8FileLogger>(this, map, obj, space);
        obj
    }

    /// Stores a new cppgc wrapper of the resource (an API reference) in the slot.
    pub unsafe fn write_external_string_resource(
        this: *mut Self,
        slot_accessor: SlotAccessorForHandle<Isolate>,
        reference_id: u32,
    ) -> i32 {
        let api_references = Isolate::api_external_references(Self::main_thread_isolate(this));
        check_with_msg!(!api_references.is_null(), c"No external references provided via API");
        let resource = *api_references.offset(reference_id as isize) as usize as *mut ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::make(Self::main_thread_isolate(this));
        ExternalStringResourceWrapper::set_resource(wrapper, resource);
        // resource_data is set up in post_process_external_string().
        CppHeapObjectWrapper::set_cpp_heap_wrappable(
            &mut CppHeapObjectWrapper::from_external_string(cast::<
                TaggedHeapObject,
                Tagged<ExternalString>,
                ExternalString,
                HeapObject,
            >(slot_accessor.object().deref_heap_object())),
            IsolateForPointerCompression::new(Self::main_thread_isolate(this)),
            wrapper as *mut rt::c_void,
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        CPP_HEAP_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn write_external_string_resource_slot_accessor_for_heap_object(
        this: *mut Self,
        slot_accessor: SlotAccessorForHeapObject,
        reference_id: u32,
    ) -> i32 {
        let api_references = Isolate::api_external_references(Self::main_thread_isolate(this));
        check_with_msg!(!api_references.is_null(), c"No external references provided via API");
        let resource = *api_references.offset(reference_id as isize) as usize as *mut ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::make(Self::main_thread_isolate(this));
        ExternalStringResourceWrapper::set_resource(wrapper, resource);
        // resource_data is set up in post_process_external_string().
        CppHeapObjectWrapper::set_cpp_heap_wrappable(
            &mut CppHeapObjectWrapper::from_external_string(cast::<
                TaggedHeapObject,
                Tagged<ExternalString>,
                ExternalString,
                HeapObject,
            >(slot_accessor.object().deref_heap_object())),
            IsolateForPointerCompression::new(Self::main_thread_isolate(this)),
            wrapper as *mut rt::c_void,
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        CPP_HEAP_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn write_external_string_resource_slot_accessor_for_root_slots(
        this: *mut Self,
        slot_accessor: SlotAccessorForRootSlots,
        reference_id: u32,
    ) -> i32 {
        let api_references = Isolate::api_external_references(Self::main_thread_isolate(this));
        check_with_msg!(!api_references.is_null(), c"No external references provided via API");
        let resource = *api_references.offset(reference_id as isize) as usize as *mut ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::make(Self::main_thread_isolate(this));
        ExternalStringResourceWrapper::set_resource(wrapper, resource);
        // resource_data is set up in post_process_external_string().
        CppHeapObjectWrapper::set_cpp_heap_wrappable(
            &mut CppHeapObjectWrapper::from_external_string(cast::<
                TaggedHeapObject,
                Tagged<ExternalString>,
                ExternalString,
                HeapObject,
            >(slot_accessor.object().deref_heap_object())),
            IsolateForPointerCompression::new(Self::main_thread_isolate(this)),
            wrapper as *mut rt::c_void,
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        CPP_HEAP_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn read_allocate_js_dispatch_entry_isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        sbxcheck!(Self::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let parameter_count = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<Code>, Code, HeapObject>(Self::read_object::<
            log::V8FileLogger,
        >(this));
        let space = Isolate::get_js_dispatch_table_space_for(
            Self::isolate(this),
            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
        );
        let mut handle =
            Factory::new_js_dispatch_handle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::push_back_copy(
            &raw mut (*this).js_dispatch_entries,
            handle,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        sbxcheck!(Self::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let parameter_count = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<Code>, Code, HeapObject>(Self::read_object::<
            log::V8FileLogger,
        >(this));
        let space = Isolate::get_js_dispatch_table_space_for(
            Self::isolate(this),
            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
        );
        let mut handle =
            Factory::new_js_dispatch_handle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::push_back_copy(
            &raw mut (*this).js_dispatch_entries,
            handle,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        sbxcheck!(Self::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let parameter_count = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<Code>, Code, HeapObject>(Self::read_object::<
            log::V8FileLogger,
        >(this));
        let space = Isolate::get_js_dispatch_table_space_for(
            Self::isolate(this),
            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
        );
        let mut handle =
            Factory::new_js_dispatch_handle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::push_back_copy(
            &raw mut (*this).js_dispatch_entries,
            handle,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_trusted_external_ref_isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::<
            DiscriminatedUnionExternalReferenceKind,
            allocator<DiscriminatedUnionExternalReferenceKind>,
        >::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource(this, slot_accessor, (*pointer).index().read_unaligned())
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
                    &raw mut (*this).trusted_dispatch_handles,
                    index as usize,
                );
                if eq_2::<JSDispatchHandleAliasTag>(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged::<Tagged<Code>, Code>(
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
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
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
                    slot_accessor.offset() as usize,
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

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::<
            DiscriminatedUnionExternalReferenceKind,
            allocator<DiscriminatedUnionExternalReferenceKind>,
        >::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource_slot_accessor_for_heap_object(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                )
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
                    &raw mut (*this).trusted_dispatch_handles,
                    index as usize,
                );
                if eq_2::<JSDispatchHandleAliasTag>(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged::<Tagged<Code>, Code>(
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
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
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
                    slot_accessor.offset() as usize,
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

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::<
            DiscriminatedUnionExternalReferenceKind,
            allocator<DiscriminatedUnionExternalReferenceKind>,
        >::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource_slot_accessor_for_root_slots(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                )
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
                    &raw mut (*this).trusted_dispatch_handles,
                    index as usize,
                );
                if eq_2::<JSDispatchHandleAliasTag>(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged::<Tagged<Code>, Code>(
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
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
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
                    slot_accessor.offset() as usize,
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

    pub unsafe fn allocate(
        this: *mut Self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        // The untrusted section can only allocate inside the sandbox. Strings can be
        // allocated in the shared heap, see ReadObject.
        rt::check!(!Self::in_untrusted_section(this) || matches!(allocation, AllocationType::Old | AllocationType::SharedOld), v8_fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
        let obj = HeapObject::from_address(Heap::allocate_raw_or_fail(
            Isolate::heap_mut(Self::isolate(this)),
            size as i32,
            allocation,
            AllocationOrigin::Runtime,
            alignment,
        ));
        obj
    }
}

impl Deserializer<LocalIsolate> {
    #[inline(always)]
    pub unsafe fn in_trusted_section(this: *const Self) -> bool {
        ((*this).section & deserializer_section_local_isolate::TRUSTED) != 0
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        untrusted_payload: ConstVector<u8>,
        trusted_payload: ConstVector<u8>,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: SnapshotTrustLevel,
    ) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = rt::table!(DESERIALIZER_LOCAL_ISOLATE_VTABLE);
        (*this).isolate = isolate;
        (*this).attached_objects = DirectHandleVector::<HeapObject>::from_local_isolate(isolate);
        (*this).source = SnapshotByteSource::new(untrusted_payload);
        (*this).magic_number = magic_number;
        (*this).new_maps = DirectHandleVector::<Map>::from_local_isolate(isolate);
        (*this).new_instruction_stream_objects = DirectHandleVector::<InstructionStream>::from_local_isolate(isolate);
        (*this).accessor_infos = DirectHandleVector::<AccessorInfo>::from_local_isolate(isolate);
        (*this).interceptor_infos = DirectHandleVector::<InterceptorInfo>::from_local_isolate(isolate);
        (*this).function_template_infos = DirectHandleVector::<FunctionTemplateInfo>::from_local_isolate(isolate);
        (*this).new_scripts = DirectHandleVector::<Script>::from_local_isolate(isolate);
        (*this).new_exposed_trusted_objects = DirectHandleVector::<ExposedTrustedObject>::from_local_isolate(isolate);
        (*this).backing_stores = VectorBackingStore_2::new();
        (*this).back_refs = VectorHeapObjectHandle::new();
        (*this).num_fixed_back_refs = 0;
        (*this).js_dispatch_entries = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        (*this).unresolved_forward_refs = VectorUnresolvedForwardRef_2::new();
        (*this).num_unresolved_forward_refs = 0;
        (*this).trusted_payload = trusted_payload;
        (*this).external_references =
            vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::new(
            );
        (*this).trusted_dispatch_handles = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        (*this).untrusted_back_refs = VectorHeapObjectHandle::new();
        (*this).trusted_export_refs = VectorU32PairUnresolvedForwardRef_2::new();
        (*this).section = if Self::has_untrusted_section(trust_level) {
            deserializer_section_local_isolate::UNTRUSTED
        } else {
            deserializer_section_local_isolate::COMBINED
        };
        (*this).deserializing_user_code = deserializing_user_code;
        (*this).next_reference_is_weak = false;
        (*this).next_reference_is_trusted_pointer = false;
        (*this).next_reference_is_protected_pointer = false;
        (*this).should_rehash = (V8_FLAGS.rehash_snapshot.to_bool() && can_rehash) || deserializing_user_code;
        (*this).to_rehash = DirectHandleVector::<HeapObject>::from_local_isolate(isolate);
        (*this).no_gc_stats = DisableGCStats::<LocalIsolate>::new();
        (*this).depth = 0;
        LocalIsolate::register_deserializer_started(isolate);
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // EMPTY_BACKING_STORE_REF_SENTINEL) in a deserialized object requiring fix-up.
        VectorBackingStore_2::push_back(
            &raw mut (*this).backing_stores,
            &mut rt::scoped(<shared_ptr<BackingStore>>::new()).0,
        );
        VectorHeapObjectHandle::reserve(&raw mut (*this).back_refs, 2048);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::reserve(&raw mut (*this).js_dispatch_entries, 512);
        let _cmp = cmp_eq_impl_8((*this).magic_number, SerializedData::MAGIC_NUMBER);
        rt::check!(_cmp, v8_fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(DESERIALIZER_LOCAL_ISOLATE_VTABLE);
        LocalIsolate::register_deserializer_finished((*this).isolate);
        DisableGCStats::<LocalIsolate>::destroy(&raw mut (*this).no_gc_stats);
        DirectHandleVector::<HeapObject>::destroy(&raw mut (*this).to_rehash);
        VectorU32PairUnresolvedForwardRef_2::destroy(&raw mut (*this).trusted_export_refs);
        VectorHeapObjectHandle::destroy(&raw mut (*this).untrusted_back_refs);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::destroy(&raw mut (*this).trusted_dispatch_handles);
        vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::destroy(
            &raw mut (*this).external_references,
        );
        VectorUnresolvedForwardRef_2::destroy(&raw mut (*this).unresolved_forward_refs);
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::destroy(&raw mut (*this).js_dispatch_entries);
        VectorHeapObjectHandle::destroy(&raw mut (*this).back_refs);
        VectorBackingStore_2::destroy_2(&raw mut (*this).backing_stores);
        DirectHandleVector::<ExposedTrustedObject>::destroy(&raw mut (*this).new_exposed_trusted_objects);
        DirectHandleVector::<Script>::destroy(&raw mut (*this).new_scripts);
        DirectHandleVector::<FunctionTemplateInfo>::destroy(&raw mut (*this).function_template_infos);
        DirectHandleVector::<InterceptorInfo>::destroy(&raw mut (*this).interceptor_infos);
        DirectHandleVector::<AccessorInfo>::destroy(&raw mut (*this).accessor_infos);
        DirectHandleVector::<InstructionStream>::destroy(&raw mut (*this).new_instruction_stream_objects);
        DirectHandleVector::<Map>::destroy(&raw mut (*this).new_maps);
        DirectHandleVector::<HeapObject>::destroy(&raw mut (*this).attached_objects);
        SerializerDeserializer::destroy(this as *mut SerializerDeserializer);
    }

    pub unsafe fn post_process_exposed_trusted_objects(this: *mut Self) {
        rt::object!(
            zone = Zone::construct(
                LocalIsolate::allocator(Self::isolate(this)),
                c"PostProcessExposedTrustedObjects".as_ptr()
            )
        );
        let range = Self::new_exposed_trusted_objects(this);
        for obj in rt::values(range.begin(), range.end()) {
            if is_2::<ExposedTrustedObject, TaggedHeapObject, BytecodeArray, CastTraitsBytecodeArray, ()>(obj.deref()) {
                let bytecode = trusted_cast::<
                    DirectHandle<ExposedTrustedObject>,
                    DirectHandle<BytecodeArray>,
                    BytecodeArray,
                    ExposedTrustedObject,
                >(obj);
                BytecodeVerifier::verify(
                    IsolateForSandbox::new::<LocalIsolate>(Self::isolate(this)),
                    indirect_handle_with_isolate_local_isolate::<BytecodeArray>(bytecode, Self::isolate(this)),
                    zone,
                );
            } else {
                ExposedTrustedObject::publish_isolate_for_sandbox(
                    obj.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<LocalIsolate>(Self::isolate(this)),
                );
            }
        }
    }

    pub unsafe fn post_process_new_js_receiver(
        this: *mut Self,
        map: Tagged<Map>,
        obj: DirectHandle<JSReceiver>,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        unreachable!()
    }

    pub unsafe fn read_object_with_space(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject> {
        // The map can't be a forward ref. If you want the map to be a forward ref,
        // then you're probably serializing the meta-map, in which case you want to
        // use the kNewContextlessMetaMap/kNewContextfulMetaMap bytecode.
        let map = cast::<DirectHandle<HeapObject>, DirectHandle<Map>, Map, HeapObject>(
            Self::read_object::<LocalLogger>(this),
        );
        // Fixed-size objects don't serialize their size, see serialize_prologue.
        let instance_size_in_words = Map::instance_size_in_words(map.arrow().arrow().arrow());
        let size_in_tagged: u32 = if instance_size_in_words == VARIABLE_SIZE_SENTINEL {
            SnapshotByteSource::get_uint30(&raw mut (*this).source)
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes = size_in_tagged.wrapping_mul(TAGGED_SIZE as u32);
        let mut allocation = space_to_allocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::SHARED_STRING_TABLE.to_bool() {
            let instance_type = Map::instance_type(map.arrow().arrow().arrow());
            if is_internalized_string(instance_type) || String::is_in_place_internalizable_instance_type(instance_type)
            {
                allocation = FactoryBase::<LocalFactory>::refine_allocation_type_for_in_place_internalizable_string(
                    LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                    allocation,
                    map.deref(),
                );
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
        let raw_obj = Self::allocate(
            this,
            allocation,
            size_in_bytes,
            HeapObject::required_alignment_in_shared_space(in_shared_space, map.deref()),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            raw_obj.arrow(),
            (*this).isolate,
            map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        memset_tagged_slot_base::<CompressedObjectSlot>(
            HeapObject::raw_field(raw_obj.arrow(), TAGGED_SIZE).base,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::uninitialized_deserialization_value(),
            ),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if is_shared_function_info_heap_object(raw_obj) {
            SharedFunctionInfo::set_age(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(raw_obj).arrow(),
                0,
            );
        } else if is_ephemeron_hash_table(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::visit_ephemeron_hash_table.
            let table = cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(raw_obj);
            memset_tagged_slot_base::<CompressedObjectSlot>(HeapObject::raw_field(cast::<Tagged<EphemeronHashTable>, TaggedHeapObject, HeapObject, EphemeronHashTable>(table).arrow(), *ELEMENTS_START_OFFSET_STATIC.p()).base, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_read_only::<Undefined>(ReadOnlyRoots::from_local_isolate(Self::isolate(this)).undefined_value()), (size_in_bytes.wrapping_sub(*ELEMENTS_START_OFFSET_STATIC.p() as u32) / TAGGED_SIZE as u32) as usize);
        }
        let obj = handle_local_isolate::<TaggedHeapObject, HeapObject>(raw_obj, Self::isolate(this));
        VectorHeapObjectHandle::push_back_copy(&raw mut (*this).back_refs, obj);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"   %*s(set obj backref %u)\n".as_ptr(),
                rt::va!(
                    (*this).depth,
                    rt::EMPTY.as_ptr(),
                    VectorHeapObjectHandle::size(&raw const (*this).back_refs).wrapping_sub(1) as i32
                ),
            );
        }
        Self::read_data_heap_object::<LocalLogger>(this, obj, 1, size_in_tagged as i32);
        Self::post_process_new_object::<LocalLogger>(this, map, obj, space);
        obj
    }

    pub unsafe fn read_allocate_js_dispatch_entry_local_isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        sbxcheck!(Self::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let parameter_count = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<Code>, Code, HeapObject>(Self::read_object::<
            LocalLogger,
        >(this));
        let space = LocalIsolate::get_js_dispatch_table_space_for(
            Self::isolate(this),
            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
        );
        let mut handle = FactoryBase::<LocalFactory>::new_js_dispatch_handle(
            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
            parameter_count as u16,
            code,
            space,
        );
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::push_back_copy(
            &raw mut (*this).js_dispatch_entries,
            handle,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        sbxcheck!(Self::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let parameter_count = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<Code>, Code, HeapObject>(Self::read_object::<
            LocalLogger,
        >(this));
        let space = LocalIsolate::get_js_dispatch_table_space_for(
            Self::isolate(this),
            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
        );
        let mut handle = FactoryBase::<LocalFactory>::new_js_dispatch_handle(
            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
            parameter_count as u16,
            code,
            space,
        );
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::push_back_copy(
            &raw mut (*this).js_dispatch_entries,
            handle,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        sbxcheck!(Self::in_trusted_section(this), c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
        let parameter_count = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = trusted_cast::<DirectHandle<HeapObject>, DirectHandle<Code>, Code, HeapObject>(Self::read_object::<
            LocalLogger,
        >(this));
        let space = LocalIsolate::get_js_dispatch_table_space_for(
            Self::isolate(this),
            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
        );
        let mut handle = FactoryBase::<LocalFactory>::new_js_dispatch_handle(
            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
            parameter_count as u16,
            code,
            space,
        );
        vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::push_back_copy(
            &raw mut (*this).js_dispatch_entries,
            handle,
        );
        HeapObject::relaxed_write_field_u32(
            host.arrow().arrow_heap_object().arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::value_mut(&raw mut handle),
        );
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_trusted_external_ref_local_isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::<
            DiscriminatedUnionExternalReferenceKind,
            allocator<DiscriminatedUnionExternalReferenceKind>,
        >::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource::<SlotAccessorForHandle<LocalIsolate>>(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                )
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
                    &raw mut (*this).trusted_dispatch_handles,
                    index as usize,
                );
                if eq_2::<JSDispatchHandleAliasTag>(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged_local_isolate::<Tagged<Code>, Code>(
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
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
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
                    slot_accessor.offset() as usize,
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

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_heap_object(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::<
            DiscriminatedUnionExternalReferenceKind,
            allocator<DiscriminatedUnionExternalReferenceKind>,
        >::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource::<SlotAccessorForHeapObject>(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                )
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
                    &raw mut (*this).trusted_dispatch_handles,
                    index as usize,
                );
                if eq_2::<JSDispatchHandleAliasTag>(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged_local_isolate::<Tagged<Code>, Code>(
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
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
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
                    slot_accessor.offset() as usize,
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

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_root_slots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::<
            DiscriminatedUnionExternalReferenceKind,
            allocator<DiscriminatedUnionExternalReferenceKind>,
        >::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource::<SlotAccessorForRootSlots>(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                )
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::from_handle(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::index_mut(
                    &raw mut (*this).trusted_dispatch_handles,
                    index as usize,
                );
                if eq_2::<JSDispatchHandleAliasTag>(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged_local_isolate::<Tagged<Code>, Code>(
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
                if V8_FLAGS.trace_deserialization.to_bool() {
                    print_f(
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
                    slot_accessor.offset() as usize,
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

    pub unsafe fn allocate(
        this: *mut Self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        // The untrusted section can only allocate inside the sandbox. Strings can be
        // allocated in the shared heap, see ReadObject.
        rt::check!(!Self::in_untrusted_section(this) || matches!(allocation, AllocationType::Old | AllocationType::SharedOld), v8_fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
        let obj = HeapObject::from_address(LocalHeap::allocate_raw_or_fail(
            LocalIsolate::heap_mut(Self::isolate(this)),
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
        type_info: std::ptr::null(),
        slots: DeserializerVtable::<Isolate> {
            destroy: Deserializer::<Isolate>::destroy,
            delete: |p0| unsafe {
                Deserializer::<Isolate>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::visit_root_pointers::<log::V8FileLogger>(
                    p0,
                    visitors::Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(
                    p0 as *mut RootVisitor,
                    visitors::Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    visitors::Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Deserializer::<Isolate>::synchronize(p0, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

pub static DESERIALIZER_LOCAL_ISOLATE_VTABLE: rt::Const<(rt::VTable<DeserializerVtable<LocalIsolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializerVtable::<LocalIsolate> {
            destroy: Deserializer::<LocalIsolate>::destroy,
            delete: |p0| unsafe {
                Deserializer::<LocalIsolate>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<LocalIsolate>::visit_root_pointers::<LocalLogger>(
                    p0,
                    visitors::Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(
                    p0 as *mut RootVisitor,
                    visitors::Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    visitors::Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Deserializer::<LocalIsolate>::synchronize(p0, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl<IsolateT: Copy> NewWith3T<Handle<HeapObject>, i32, ReferenceDescriptor<IsolateT>, (), ()>
    for UnresolvedForwardRef<IsolateT>
{
    #[inline(always)]
    unsafe fn new(object: Handle<HeapObject>, offset: i32, descr: ReferenceDescriptor<IsolateT>) -> Self {
        UnresolvedForwardRef::<IsolateT>::new(object, offset, descr)
    }
}

rt::forward!(Deserializer<Isolate> as InTrustedSection: in_trusted_section(this: *const Self) -> bool = Deserializer::<Isolate>::in_trusted_section);
rt::forward!(Deserializer<LocalIsolate> as InTrustedSection: in_trusted_section(this: *const Self) -> bool = Deserializer::<LocalIsolate>::in_trusted_section);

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

impl StringTableInsertionKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringTableKey::destroy(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn get_handle_for_insertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        (*this).string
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
        type_info: std::ptr::null(),
        slots: StringTableInsertionKeyVtable {
            destroy: StringTableInsertionKey::destroy,
            delete: |p0| unsafe {
                StringTableInsertionKey::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_thin_string: |p0| unsafe { StringTableKey::is_thin_string(p0 as *mut StringTableKey) },
            unwrap_thin_string: |p0| unsafe { StringTableKey::unwrap_thin_string(p0 as *mut StringTableKey) },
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
    pub object: Handle<HeapObject>,
    pub offset: i32,
}

impl SlotAccessorForHeapObject {
    #[inline]
    pub unsafe fn for_slot_index(object: Handle<HeapObject>, index: i32) -> Self {
        Self::new(object, index.wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn for_slot_offset(object: Handle<HeapObject>, offset: i32) -> Self { Self::new(object, offset) }

    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot {
        HeapObject::raw_maybe_weak_field(self.object.arrow_heap_object().arrow(), self.offset)
    }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        HeapObject::raw_external_pointer_field(
            self.object.arrow_heap_object().arrow(),
            self.offset,
            CppHeapPointerTagRange::new(tag),
        )
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<HeapObject> { self.object }

    #[inline]
    pub unsafe fn offset(self) -> i32 { self.offset }

    /// Writes the given value to this slot, with an offset (e.g. for repeat
    /// writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn write(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mut mode: WriteBarrierMode,
    ) -> i32 {
        let current_slot = (*this).slot().base.add(slot_offset as u32);
        current_slot.relaxed_store(value);
        if !matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER)
            && fast_in_read_only_space_or_small_smi_maybe_object(value)
        {
            // TODO(jgruber): Remove this once WriteBarrier::ForValue() contains the
            // same check.
            mode = WriteBarrierMode::SKIP_WRITE_BARRIER;
        }
        WriteBarrier::for_value_maybe_object((*this).object.deref_heap_object(), current_slot, value, mode);
        1
    }

    #[inline]
    pub unsafe fn write_heap_object(
        this: *mut Self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::write(this, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<HeapObjectReference>(TaggedUnion::<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_other(value, ref_type)), slot_offset, mode)
    }

    #[inline]
    pub unsafe fn write_heap_object_direct_handle(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::write_heap_object(this, value.deref_heap_object(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn write_trusted_pointer_to(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 {
        // Only ExposedTrustedObjects can be referenced via indirect pointers, so
        // we must have one of these objects here. See the comments in
        // trusted-object.h for more details.
        let object =
            trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(value);
        let instance_type = Map::instance_type(HeapObject::map(value.arrow()).arrow());
        let shared = SharedFlag::new(HeapLayout::in_any_shared_space(value));
        let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
        let dest = HeapObject::raw_trusted_pointer_field(
            (*this).object.arrow_heap_object().arrow(),
            (*this).offset,
            CppHeapPointerTagRange::new(tag),
        );
        dest.store(object);
        WriteBarrier::for_trusted_pointer((*this).object.deref_heap_object(), dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn write_protected_pointer_to(
        this: *mut Self,
        value: Tagged<TrustedObject>,
        mode: WriteBarrierMode,
    ) -> i32 {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(
            (*this).object.deref_heap_object(),
        );
        let dest = TrustedObject::raw_protected_pointer_field(host.arrow(), (*this).offset);
        dest.base.store(TaggedObject::from_tagged_impl(value.base.base));
        WriteBarrier::for_protected_pointer(host, dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn new(object: Handle<HeapObject>, offset: i32) -> Self { Self { object, offset } }
}

rt::forward!(SlotAccessorForHeapObject as Write: write(this: *mut Self, value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, slot_offset: i32, mode: WriteBarrierMode) -> i32 = Self::write);
rt::forward!(SlotAccessorForHeapObject as WriteHeapObject: write(this: *mut Self, value: TaggedHeapObject, ref_type: HeapObjectReferenceType, slot_offset: i32, mode: WriteBarrierMode) -> i32 = Self::write_heap_object);
rt::forward!(SlotAccessorForHeapObject as WriteHeapObjectDirectHandle: write(this: *mut Self, value: DirectHandle<HeapObject>, ref_type: HeapObjectReferenceType, slot_offset: i32, mode: WriteBarrierMode) -> i32 = Self::write_heap_object_direct_handle);
rt::forward!(SlotAccessorForHeapObject as WriteTrustedPointerTo: write_trusted_pointer_to(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 = Self::write_trusted_pointer_to);
rt::forward!(SlotAccessorForHeapObject as WriteProtectedPointerTo: write_protected_pointer_to(this: *mut Self, value: Tagged<TrustedObject>, mode: WriteBarrierMode) -> i32 = Self::write_protected_pointer_to);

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
    pub unsafe fn object(self) -> Handle<HeapObject> { unreachable!() }

    #[inline]
    pub unsafe fn offset(self) -> i32 { unreachable!() }

    /// Writes the given value to this slot, with an offset (e.g. for repeat
    /// writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn write(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        let current_slot = (*this).slot().base.add(slot_offset as u32);
        current_slot.relaxed_store(value);
        1
    }

    #[inline]
    pub unsafe fn write_heap_object(
        this: *mut Self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::write(this, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<HeapObjectReference>(TaggedUnion::<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_other(value, ref_type)), slot_offset, mode)
    }

    #[inline]
    pub unsafe fn write_heap_object_direct_handle(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::write_heap_object(this, value.deref_heap_object(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn write_trusted_pointer_to(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_protected_pointer_to(
        this: *mut Self,
        value: Tagged<TrustedObject>,
        mode: WriteBarrierMode,
    ) -> i32 {
        unreachable!()
    }
}

rt::forward!(SlotAccessorForRootSlots as Write: write(this: *mut Self, value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, slot_offset: i32, mode: WriteBarrierMode) -> i32 = Self::write);
rt::forward!(SlotAccessorForRootSlots as WriteHeapObject: write(this: *mut Self, value: TaggedHeapObject, ref_type: HeapObjectReferenceType, slot_offset: i32, mode: WriteBarrierMode) -> i32 = Self::write_heap_object);
rt::forward!(SlotAccessorForRootSlots as WriteHeapObjectDirectHandle: write(this: *mut Self, value: DirectHandle<HeapObject>, ref_type: HeapObjectReferenceType, slot_offset: i32, mode: WriteBarrierMode) -> i32 = Self::write_heap_object_direct_handle);
rt::forward!(SlotAccessorForRootSlots as WriteTrustedPointerTo: write_trusted_pointer_to(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 = Self::write_trusted_pointer_to);
rt::forward!(SlotAccessorForRootSlots as WriteProtectedPointerTo: write_protected_pointer_to(this: *mut Self, value: Tagged<TrustedObject>, mode: WriteBarrierMode) -> i32 = Self::write_protected_pointer_to);

/// A SlotAccessor for creating a Handle, which saves a Handle allocation when
/// a Handle already exists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHandle<IsolateT> {
    pub handle: *mut DirectHandle<HeapObject>,
    pub isolate: *mut IsolateT,
}

impl<IsolateT: Copy> SlotAccessorForHandle<IsolateT> {
    #[inline]
    pub unsafe fn new(handle: *mut DirectHandle<HeapObject>, isolate: *mut IsolateT) -> Self {
        Self { handle, isolate }
    }

    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot { unreachable!() }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot { unreachable!() }

    #[inline]
    pub unsafe fn object(self) -> Handle<HeapObject> { unreachable!() }

    #[inline]
    pub unsafe fn offset(self) -> i32 { unreachable!() }

    #[inline]
    pub unsafe fn write(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_heap_object(
        this: *mut Self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32
    where
        TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject>,
    {
        *(*this).handle =
            <TaggedHeapObject as ast::DirectHandle<IsolateT, HeapObject>>::direct_handle(value, (*this).isolate);
        1
    }

    #[inline]
    pub unsafe fn write_heap_object_direct_handle(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        *(*this).handle = value;
        1
    }

    #[inline]
    pub unsafe fn write_trusted_pointer_to(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_protected_pointer_to(
        this: *mut Self,
        value: Tagged<TrustedObject>,
        mode: WriteBarrierMode,
    ) -> i32 {
        unreachable!()
    }
}

impl<IsolateT: Copy> Write for SlotAccessorForHandle<IsolateT> {
    #[inline(always)]
    unsafe fn write(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        SlotAccessorForHandle::<IsolateT>::write(this, value, slot_offset, mode)
    }
}

impl<IsolateT: Copy> WriteHeapObject for SlotAccessorForHandle<IsolateT>
where
    TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject>,
{
    #[inline(always)]
    unsafe fn write(
        this: *mut Self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        SlotAccessorForHandle::<IsolateT>::write_heap_object(this, value, ref_type, slot_offset, mode)
    }
}

impl<IsolateT: Copy> WriteHeapObjectDirectHandle for SlotAccessorForHandle<IsolateT> {
    #[inline(always)]
    unsafe fn write(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        SlotAccessorForHandle::<IsolateT>::write_heap_object_direct_handle(this, value, ref_type, slot_offset, mode)
    }
}

impl<IsolateT: Copy> WriteTrustedPointerTo for SlotAccessorForHandle<IsolateT> {
    #[inline(always)]
    unsafe fn write_trusted_pointer_to(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 {
        SlotAccessorForHandle::<IsolateT>::write_trusted_pointer_to(this, value, mode)
    }
}

impl<IsolateT: Copy> WriteProtectedPointerTo for SlotAccessorForHandle<IsolateT> {
    #[inline(always)]
    unsafe fn write_protected_pointer_to(this: *mut Self, value: Tagged<TrustedObject>, mode: WriteBarrierMode) -> i32 {
        SlotAccessorForHandle::<IsolateT>::write_protected_pointer_to(this, value, mode)
    }
}

pub trait WriteHeapObject: Sized {
    unsafe fn write(
        this: *mut Self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32;
}

pub trait WriteTrustedPointerTo: Sized {
    unsafe fn write_trusted_pointer_to(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32;
}

pub trait WriteHeapObjectDirectHandle: Sized {
    unsafe fn write(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32;
}

pub trait WriteProtectedPointerTo: Sized {
    unsafe fn write_protected_pointer_to(this: *mut Self, value: Tagged<TrustedObject>, mode: WriteBarrierMode) -> i32;
}

pub const SYNCHRONIZE_EXPECTED: u8 = SerializerDeserializer::SYNCHRONIZE;

pub trait ReadObject: Sized {
    unsafe fn read_object(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject>;
}

pub trait V8FileLogger<T>: Sized {
    unsafe fn v8_file_logger(this: *const Self) -> *mut T;
}

pub trait MapCreate: Sized {
    unsafe fn map_create(this: *mut Self, map: Tagged<Map>);
}

pub trait MapDetails: Sized {
    unsafe fn map_details(this: *mut Self, map: Tagged<Map>);
}

pub trait ScriptDetails: Sized {
    unsafe fn script_details(this: *mut Self, script: Tagged<Script>);
}

pub trait ScriptEvent: Sized {
    unsafe fn script_event(this: *mut Self, type_: ScriptEventType, script_id: i32);
}

pub unsafe fn compute_raw_hash_field_isolate(isolate: *mut Isolate, string: Tagged<String>) -> u32 {
    // Make sure raw_hash_field() is computed.
    Name::ensure_hash_with_access_guard(
        string.arrow() as *mut Name,
        &rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0,
    );
    Name::raw_hash_field(string.arrow() as *const Name)
}

pub unsafe fn compute_raw_hash_field_local_isolate(isolate: *mut LocalIsolate, string: Tagged<String>) -> u32 {
    // Make sure raw_hash_field() is computed.
    {
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        Name::ensure_hash_with_access_guard(string.arrow() as *mut Name, {
            SharedStringAccessGuardIfNeeded::construct(t.p(), isolate);
            t.live()
        });
    }
    Name::raw_hash_field(string.arrow() as *const Name)
}

impl StringTableInsertionKey {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle<InternalizedString>,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(
            compute_raw_hash_field_isolate(
                isolate,
                <Tagged<String>>::from_tagged::<InternalizedString>(string.deref()),
            ),
            String::length(string.arrow().arrow().arrow() as *const String),
        );
        (*this).base.vptr = rt::table!(STRING_TABLE_INSERTION_KEY_VTABLE);
        (*this).string = string;
    }
}

rt::forward!(StringTableInsertionKey as Construct<Isolate>: construct(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<InternalizedString>, deserializing_user_code: DeserializingUserCodeOption) = Self::construct);

impl StringTableInsertionKey {
    pub unsafe fn construct_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        string: DirectHandle<InternalizedString>,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(
            compute_raw_hash_field_local_isolate(
                isolate,
                <Tagged<String>>::from_tagged::<InternalizedString>(string.deref()),
            ),
            String::length(string.arrow().arrow().arrow() as *const String),
        );
        (*this).base.vptr = rt::table!(STRING_TABLE_INSERTION_KEY_VTABLE);
        (*this).string = string;
    }
}

rt::forward!(StringTableInsertionKey as Construct<LocalIsolate>: construct(this: *mut Self, isolate: *mut LocalIsolate, string: DirectHandle<InternalizedString>, deserializing_user_code: DeserializingUserCodeOption) = Self::construct_local_isolate);

impl StringTableInsertionKey {
    pub unsafe fn is_match_isolate(this: *mut Self, isolate: *mut Isolate, string: Tagged<String>) -> bool {
        // We want to compare the content of two strings here.
        String::slow_equals_with_access_guard(
            (*this).string.arrow().arrow().arrow() as *const String,
            string,
            &rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0,
        )
    }

    pub unsafe fn is_match_local_isolate(this: *mut Self, isolate: *mut LocalIsolate, string: Tagged<String>) -> bool {
        // We want to compare the content of two strings here.
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        String::slow_equals_with_access_guard((*this).string.arrow().arrow().arrow() as *const String, string, {
            SharedStringAccessGuardIfNeeded::construct(t.p(), isolate);
            t.live()
        })
    }
}

rt::forward!(StringTableInsertionKey as IsMatch<Isolate>: is_match(this: *mut Self, isolate: *mut Isolate, string: Tagged<String>) -> bool = Self::is_match_isolate);
rt::forward!(StringTableInsertionKey as IsMatch<LocalIsolate>: is_match(this: *mut Self, isolate: *mut LocalIsolate, string: Tagged<String>) -> bool = Self::is_match_local_isolate);

pub unsafe fn no_external_references_callback() {
    // The following check will trigger if a function or object template
    // with references to native functions have been deserialized from
    // snapshot, but no actual external references were provided when the
    // isolate was created.
    fatal!(c"No external references provided via API")
}

pub unsafe fn post_process_external_string(string: Tagged<ExternalString>, isolate: *mut Isolate) {
    ExternalString::init_resource_data_after_deserialization(string.arrow(), isolate);
    Heap::register_external_string(Isolate::heap_mut(isolate), <Tagged<String>>::from_tagged::<ExternalString>(string));
}

rt::forward!(Deserializer<Isolate> as PostProcessNewJsReceiver: post_process_new_js_receiver(this: *mut Self, map: Tagged<Map>, obj: DirectHandle<JSReceiver>, instance_type: InstanceType, space: SnapshotSpace) = Deserializer::<Isolate>::post_process_new_js_receiver);
rt::forward!(Deserializer<LocalIsolate> as PostProcessNewJsReceiver: post_process_new_js_receiver(this: *mut Self, map: Tagged<Map>, obj: DirectHandle<JSReceiver>, instance_type: InstanceType, space: SnapshotSpace) = Deserializer::<LocalIsolate>::post_process_new_js_receiver);

pub trait MakeThin<IsolateT>: Sized {
    unsafe fn make_thin(this: *mut String, isolate: *mut IsolateT, internalized: Tagged<InternalizedString>);
}

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut StringTableInsertionKey,
        isolate: *mut T,
        string: DirectHandle<InternalizedString>,
        deserializing_user_code: DeserializingUserCodeOption,
    );
}

pub trait PostProcessNewJsReceiver: Sized {
    unsafe fn post_process_new_js_receiver(
        this: *mut Self,
        map: Tagged<Map>,
        obj: DirectHandle<JSReceiver>,
        instance_type: InstanceType,
        space: SnapshotSpace,
    );
}

pub unsafe fn space_to_allocation(space: SnapshotSpace) -> AllocationType {
    match space {
        SnapshotSpace::Code => AllocationType::Code,
        SnapshotSpace::Old => AllocationType::Old,
        SnapshotSpace::ReadOnlyHeap => AllocationType::ReadOnly,
        SnapshotSpace::Trusted => AllocationType::Trusted,
    }
}

rt::forward!(Deserializer<Isolate> as ReadObject: read_object(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject> = Deserializer::<Isolate>::read_object_with_space);
rt::forward!(Deserializer<LocalIsolate> as ReadObject: read_object(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject> = Deserializer::<LocalIsolate>::read_object_with_space);

pub trait Allocate: Sized {
    unsafe fn allocate(
        this: *mut Self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject;
}

pub trait Root: Sized {
    unsafe fn root(this: *const Self, index: RootIndex) -> TaggedObject;
}

pub trait ReadReadOnlyHeapRef<SlotAccessor>: Sized {
    unsafe fn read_read_only_heap_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadRootArray<SlotAccessor>: Sized {
    unsafe fn read_root_array(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadExternalReference<SlotAccessor>: Sized {
    unsafe fn read_external_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadRawExternalReference<SlotAccessor>: Sized {
    unsafe fn read_raw_external_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadRegisterPendingForwardRef<SlotAccessor>: Sized {
    unsafe fn read_register_pending_forward_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadResolvePendingForwardRef<SlotAccessor>: Sized {
    unsafe fn read_resolve_pending_forward_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadVariableRawData<SlotAccessor>: Sized {
    unsafe fn read_variable_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadApiReference<SlotAccessor>: Sized {
    unsafe fn read_api_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadInitializeSelfTrustedPointer<SlotAccessor>: Sized {
    unsafe fn read_initialize_self_trusted_pointer(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadAllocateJsDispatchEntry<SlotAccessor>: Sized {
    unsafe fn read_allocate_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadJsDispatchEntry<SlotAccessor>: Sized {
    unsafe fn read_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadTrustedExportRef<SlotAccessor>: Sized {
    unsafe fn read_trusted_export_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadTrustedExternalRef<SlotAccessor>: Sized {
    unsafe fn read_trusted_external_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadFixedRawData<SlotAccessor>: Sized {
    unsafe fn read_fixed_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadExtendedMapBitfieldEx<SlotAccessor>: Sized {
    unsafe fn read_extended_map_bitfield_ex(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub unsafe fn snapshot_space_name(space: SnapshotSpace) -> *const i8 {
    match space {
        SnapshotSpace::ReadOnlyHeap => c"ReadOnlyHeap".as_ptr(),
        SnapshotSpace::Old => c"Old".as_ptr(),
        SnapshotSpace::Code => c"Code".as_ptr(),
        SnapshotSpace::Trusted => c"Trusted".as_ptr(),
    }
}

impl Deserializer<Isolate> {
    pub unsafe fn read_read_only_heap_ref<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
    {
        let encoded = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let chunk_index = encoded >> SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS;
        let chunk_offset =
            (encoded & ((1 << SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS) - 1)) << OBJECT_ALIGNMENT_BITS;
        let read_only_space = Heap::read_only_space(Isolate::heap_mut(Self::isolate(this)));
        let page = *vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::index(
            ReadOnlySpace::pages(read_only_space),
            chunk_index as usize,
        );
        let address = ReadOnlyPage::offset_to_address(page, chunk_offset as usize);
        let heap_object = HeapObject::from_address(address);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(heap_object.base, *stdout.p());
            print_f(c"\n".as_ptr(), rt::va!());
        }
        Self::write_heap_pointer::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_root_array<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        let id = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let _cmp = cmp_lt_impl_lhs_usize(id, RootsTable::ENTRIES_COUNT);
        rt::check!(_cmp, v8_fatal, c"id < RootsTable::kEntriesCount");
        let root_index = RootIndex::from_raw(id as u16);
        let heap_object =
            DirectHandle::<HeapObject>::from_handle(cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(
                Isolate::root_handle(Self::isolate(this), root_index),
            ));
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::write_heap_pointer_direct_handle::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            if RootsTable::is_read_only(root_index) {
                WriteBarrierMode::SKIP_WRITE_BARRIER
            } else {
                WriteBarrierMode::UPDATE_WRITE_BARRIER
            },
        )
    }
}

impl Deserializer<LocalIsolate> {
    pub unsafe fn read_read_only_heap_ref<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
    {
        let encoded = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let chunk_index = encoded >> SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS;
        let chunk_offset =
            (encoded & ((1 << SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS) - 1)) << OBJECT_ALIGNMENT_BITS;
        let read_only_space = LocalHeap::read_only_space(LocalIsolate::heap_mut(Self::isolate(this)));
        let page = *vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::index(
            ReadOnlySpace::pages(read_only_space),
            chunk_index as usize,
        );
        let address = ReadOnlyPage::offset_to_address(page, chunk_offset as usize);
        let heap_object = HeapObject::from_address(address);
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(heap_object.base, *stdout.p());
            print_f(c"\n".as_ptr(), rt::va!());
        }
        Self::write_heap_pointer::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_root_array<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
    {
        let id = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let _cmp = cmp_lt_impl_lhs_usize(id, RootsTable::ENTRIES_COUNT);
        rt::check!(_cmp, v8_fatal, c"id < RootsTable::kEntriesCount");
        let root_index = RootIndex::from_raw(id as u16);
        let heap_object =
            DirectHandle::<HeapObject>::from_handle(cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(
                LocalIsolate::root_handle(Self::isolate(this), root_index),
            ));
        if V8_FLAGS.trace_deserialization.to_bool() {
            print_f(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::write_heap_pointer_direct_handle::<SlotAccessor>(
            this,
            slot_accessor,
            heap_object,
            Self::get_and_reset_next_reference_descriptor(this),
            if RootsTable::is_read_only(root_index) {
                WriteBarrierMode::SKIP_WRITE_BARRIER
            } else {
                WriteBarrierMode::UPDATE_WRITE_BARRIER
            },
        )
    }

    pub unsafe fn write_external_string_resource<SlotAccessor: Copy>(
        this: *mut Self,
        slot_accessor: SlotAccessor,
        reference_id: u32,
    ) -> i32 {
        // This is unsupported currently - the wrapper is a cppgc object, which
        // can't be allocated from a background thread.
        fatal!(c"External strings are not supported in off-thread deserialization")
    }
}

impl<SlotAccessor: Copy> ReadReadOnlyHeapRef<SlotAccessor> for Deserializer<Isolate>
where
    SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
{
    #[inline(always)]
    unsafe fn read_read_only_heap_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<Isolate>::read_read_only_heap_ref::<SlotAccessor>(this, data, slot_accessor)
    }
}

impl<SlotAccessor: Copy> ReadReadOnlyHeapRef<SlotAccessor> for Deserializer<LocalIsolate>
where
    SlotAccessor: WriteTrustedPointerTo + WriteHeapObject,
{
    #[inline(always)]
    unsafe fn read_read_only_heap_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<LocalIsolate>::read_read_only_heap_ref::<SlotAccessor>(this, data, slot_accessor)
    }
}

impl<SlotAccessor: Copy> ReadRootArray<SlotAccessor> for Deserializer<Isolate>
where
    SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
{
    #[inline(always)]
    unsafe fn read_root_array(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<Isolate>::read_root_array::<SlotAccessor>(this, data, slot_accessor)
    }
}

impl<SlotAccessor: Copy> ReadRootArray<SlotAccessor> for Deserializer<LocalIsolate>
where
    SlotAccessor: WriteTrustedPointerTo + WriteProtectedPointerTo + WriteHeapObjectDirectHandle,
{
    #[inline(always)]
    unsafe fn read_root_array(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<LocalIsolate>::read_root_array::<SlotAccessor>(this, data, slot_accessor)
    }
}

pub trait InTrustedSection: Sized {
    unsafe fn in_trusted_section(this: *const Self) -> bool;
}

impl<IsolateT: Copy> ReadExternalReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_external_reference(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_external_reference(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExternalReference<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_external_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_external_reference_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExternalReference<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_external_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_external_reference_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRawExternalReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_raw_external_reference(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_raw_external_reference(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRawExternalReference<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_raw_external_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_raw_external_reference_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRawExternalReference<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_raw_external_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_raw_external_reference_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRegisterPendingForwardRef<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_register_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_register_pending_forward_ref(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRegisterPendingForwardRef<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_register_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        Deserializer::<IsolateT>::read_register_pending_forward_ref_slot_accessor_for_heap_object(
            this,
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
    unsafe fn read_register_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        Deserializer::<IsolateT>::read_register_pending_forward_ref_slot_accessor_for_root_slots(
            this,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadResolvePendingForwardRef<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_resolve_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_resolve_pending_forward_ref(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadResolvePendingForwardRef<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_resolve_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        Deserializer::<IsolateT>::read_resolve_pending_forward_ref_slot_accessor_for_heap_object(
            this,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadResolvePendingForwardRef<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_resolve_pending_forward_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        Deserializer::<IsolateT>::read_resolve_pending_forward_ref_slot_accessor_for_root_slots(
            this,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadVariableRawData<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_variable_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_variable_raw_data(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadVariableRawData<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_variable_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_variable_raw_data_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadVariableRawData<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_variable_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_variable_raw_data_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<IsolateT: Copy> ReadApiReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_api_reference(this, data, slot_accessor)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<IsolateT: Copy> ReadApiReference<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_api_reference_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<IsolateT: Copy> ReadApiReference<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    IsolateT: AsIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_api_reference_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

pub trait WriteExternalStringResource<SlotAccessor>: Sized {
    unsafe fn write_external_string_resource(this: *mut Self, slot_accessor: SlotAccessor, reference_id: u32) -> i32;
}

rt::forward!(Deserializer<Isolate> as WriteExternalStringResource<SlotAccessorForHandle<Isolate>>: write_external_string_resource(this: *mut Self, slot_accessor: SlotAccessorForHandle<Isolate>, reference_id: u32) -> i32 = Deserializer::<Isolate>::write_external_string_resource);
rt::forward!(Deserializer<Isolate> as WriteExternalStringResource<SlotAccessorForHeapObject>: write_external_string_resource(this: *mut Self, slot_accessor: SlotAccessorForHeapObject, reference_id: u32) -> i32 = Deserializer::<Isolate>::write_external_string_resource_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as WriteExternalStringResource<SlotAccessorForRootSlots>: write_external_string_resource(this: *mut Self, slot_accessor: SlotAccessorForRootSlots, reference_id: u32) -> i32 = Deserializer::<Isolate>::write_external_string_resource_slot_accessor_for_root_slots);

impl<SlotAccessor: Copy> WriteExternalStringResource<SlotAccessor> for Deserializer<LocalIsolate> {
    #[inline(always)]
    unsafe fn write_external_string_resource(this: *mut Self, slot_accessor: SlotAccessor, reference_id: u32) -> i32 {
        Deserializer::<LocalIsolate>::write_external_string_resource::<SlotAccessor>(this, slot_accessor, reference_id)
    }
}

pub trait Write: Sized {
    unsafe fn write(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32;
}

impl<IsolateT: Copy> ReadInitializeSelfTrustedPointer<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_initialize_self_trusted_pointer(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_initialize_self_trusted_pointer(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadInitializeSelfTrustedPointer<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_initialize_self_trusted_pointer(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        Deserializer::<IsolateT>::read_initialize_self_trusted_pointer_slot_accessor_for_heap_object(
            this,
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
    unsafe fn read_initialize_self_trusted_pointer(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        Deserializer::<IsolateT>::read_initialize_self_trusted_pointer_slot_accessor_for_root_slots(
            this,
            data,
            slot_accessor,
        )
    }
}

rt::forward!(Deserializer<Isolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHandle<Isolate>>: read_allocate_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<Isolate>) -> i32 = Deserializer::<Isolate>::read_allocate_js_dispatch_entry_isolate);
rt::forward!(Deserializer<Isolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>: read_allocate_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Deserializer::<Isolate>::read_allocate_js_dispatch_entry_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>: read_allocate_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Deserializer::<Isolate>::read_allocate_js_dispatch_entry_slot_accessor_for_root_slots);
rt::forward!(Deserializer<LocalIsolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHandle<LocalIsolate>>: read_allocate_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<LocalIsolate>) -> i32 = Deserializer::<LocalIsolate>::read_allocate_js_dispatch_entry_local_isolate);
rt::forward!(Deserializer<LocalIsolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>: read_allocate_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Deserializer::<LocalIsolate>::read_allocate_js_dispatch_entry_slot_accessor_for_heap_object);
rt::forward!(Deserializer<LocalIsolate> as ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>: read_allocate_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Deserializer::<LocalIsolate>::read_allocate_js_dispatch_entry_slot_accessor_for_root_slots);

impl<IsolateT: Copy> ReadJsDispatchEntry<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
{
    #[inline(always)]
    unsafe fn read_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_js_dispatch_entry(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadJsDispatchEntry<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
{
    #[inline(always)]
    unsafe fn read_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_js_dispatch_entry_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadJsDispatchEntry<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
{
    #[inline(always)]
    unsafe fn read_js_dispatch_entry(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_js_dispatch_entry_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadTrustedExportRef<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_trusted_export_ref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_trusted_export_ref(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadTrustedExportRef<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_trusted_export_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_trusted_export_ref_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadTrustedExportRef<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_trusted_export_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_trusted_export_ref_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

rt::forward!(Deserializer<Isolate> as ReadTrustedExternalRef<SlotAccessorForHandle<Isolate>>: read_trusted_external_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<Isolate>) -> i32 = Deserializer::<Isolate>::read_trusted_external_ref_isolate);
rt::forward!(Deserializer<Isolate> as ReadTrustedExternalRef<SlotAccessorForHeapObject>: read_trusted_external_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Deserializer::<Isolate>::read_trusted_external_ref_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as ReadTrustedExternalRef<SlotAccessorForRootSlots>: read_trusted_external_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Deserializer::<Isolate>::read_trusted_external_ref_slot_accessor_for_root_slots);
rt::forward!(Deserializer<LocalIsolate> as ReadTrustedExternalRef<SlotAccessorForHandle<LocalIsolate>>: read_trusted_external_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<LocalIsolate>) -> i32 = Deserializer::<LocalIsolate>::read_trusted_external_ref_local_isolate);
rt::forward!(Deserializer<LocalIsolate> as ReadTrustedExternalRef<SlotAccessorForHeapObject>: read_trusted_external_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Deserializer::<LocalIsolate>::read_trusted_external_ref_slot_accessor_for_heap_object);
rt::forward!(Deserializer<LocalIsolate> as ReadTrustedExternalRef<SlotAccessorForRootSlots>: read_trusted_external_ref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Deserializer::<LocalIsolate>::read_trusted_external_ref_slot_accessor_for_root_slots);

impl<IsolateT: Copy> ReadFixedRawData<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_fixed_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_fixed_raw_data(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadFixedRawData<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_fixed_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_fixed_raw_data_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadFixedRawData<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_fixed_raw_data(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_fixed_raw_data_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExtendedMapBitfieldEx<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_extended_map_bitfield_ex(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_extended_map_bitfield_ex(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExtendedMapBitfieldEx<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_extended_map_bitfield_ex(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        Deserializer::<IsolateT>::read_extended_map_bitfield_ex_slot_accessor_for_heap_object(this, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExtendedMapBitfieldEx<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_extended_map_bitfield_ex(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_extended_map_bitfield_ex_slot_accessor_for_root_slots(this, data, slot_accessor)
    }
}

rt::forward!(Deserializer<Isolate> as Allocate: allocate(this: *mut Self, allocation: AllocationType, size: u32, alignment: AllocationAlignment) -> TaggedHeapObject = Deserializer::<Isolate>::allocate);
rt::forward!(Deserializer<LocalIsolate> as Allocate: allocate(this: *mut Self, allocation: AllocationType, size: u32, alignment: AllocationAlignment) -> TaggedHeapObject = Deserializer::<LocalIsolate>::allocate);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
