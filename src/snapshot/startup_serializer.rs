// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/startup-serializer.cc, src/snapshot/startup-serializer.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__hash_table::__Cr_op_ne_T_T_abc4b;
use crate::lib::__vector::vector::vector_Tagged_Context;
use crate::lib::unordered_set::unordered_set_Tagged_Object_Hasher;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::v8threads::ThreadManager;
use crate::src::handles::global_handles::{EternalHandles, GlobalHandleVector, GlobalHandleVector_Iterator_, GlobalHandles};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::heap::{Heap, heap_iterate_roots_mode};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo_Tagged_HeapObject, IsFunctionTemplateInfo_Tagged_HeapObject, IsInterceptorInfo,
    IsScript_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject,
};
use crate::src::objects::objects::{Print, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, UncompiledData};
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag, root};
use crate::src::roots::roots::{ReadOnlyRoots, root_index};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::{Serializer, Serializer_ObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializer_SlotType};
use crate::src::snapshot::shared_heap_serializer::SharedHeapSerializer;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::utils::PrintF;

/// The isolate roots may not point at context-specific objects during
/// serialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeIsolateScope {
    pub isolate_: *mut Isolate,
    pub feedback_vectors_for_profiling_tools_: Tagged_Object,
    pub detached_contexts_: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
}

impl rt::Destroy for SanitizeIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SanitizeIsolateScope) { SanitizeIsolateScope::dtor(this) }
}

impl SanitizeIsolateScope {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        allow_active_isolate_for_testing: bool,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> Self {
        let this = Self {
            isolate_: isolate,
            feedback_vectors_for_profiling_tools_: Heap::feedback_vectors_for_profiling_tools(Isolate::heap(isolate)),
            detached_contexts_: Heap::detached_contexts(Isolate::heap(isolate)),
        };
        Isolate::SetFeedbackVectorsForProfilingTools(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            ),
        );
        Heap::SetDetachedContexts(
            Isolate::heap(isolate),
            internal_Tagged_c3d49::<WeakArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakArrayList>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_weak_array_list(),
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Restore saved fields.
        Isolate::SetFeedbackVectorsForProfilingTools((*this).isolate_, (*this).feedback_vectors_for_profiling_tools_);
        Heap::SetDetachedContexts(Isolate::heap((*this).isolate_), (*this).detached_contexts_);
    }
}

impl StartupSerializer {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: Flags<u32, u32>,
        shared_heap_serializer: *mut SharedHeapSerializer,
    ) {
        RootsSerializer::ctor(this as *mut RootsSerializer, isolate, flags, root_index::kFirstStrongRoot);
        *(this as *mut *const rt::Table) = &raw const StartupSerializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_heap_serializer_ = shared_heap_serializer;
        (*this).accessor_infos_ = GlobalHandleVector::<AccessorInfo>::new(Isolate::heap(isolate));
        (*this).interceptor_infos_ = GlobalHandleVector::<InterceptorInfo>::new(Isolate::heap(isolate));
        (*this).function_template_infos_ = GlobalHandleVector::<FunctionTemplateInfo>::new(Isolate::heap(isolate));
        Serializer::InitializeCodeAddressMap(this as *mut Serializer);
        // This serializes any external reference which don't encode to their own
        // index. This is so that the deserializer can verify that any entries that
        // were deduplicated during serialization are also deduplicated in the
        // deserializing binary.
        let table = Isolate::external_reference_table(isolate);
        for i in 0..ExternalReferenceTable::kSizeIsolateIndependent as u32 {
            let encoded_reference =
                Serializer::EncodeExternalReference(this as *mut Serializer, ExternalReferenceTable::address(table, i));
            if encoded_reference.index() != i {
                SnapshotByteSink::PutUint30(&raw mut (*this).base.base.sink_, i, c"expected reference index".as_ptr());
                SnapshotByteSink::PutUint30(
                    &raw mut (*this).base.base.sink_,
                    encoded_reference.index(),
                    c"actual reference index".as_ptr(),
                );
            }
        }
        SnapshotByteSink::PutUint30(
            &raw mut (*this).base.base.sink_,
            ExternalReferenceTable::kSizeIsolateIndependent as u32,
            c"end of deduplicated reference indices".as_ptr(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const StartupSerializer_VTABLE.0.0.slots as *const rt::Table;
        // Restore redirections removed during serialization.
        let mut begin_1 = GlobalHandleVector::<AccessorInfo>::begin(&raw mut (*this).accessor_infos_);
        let end_1 = GlobalHandleVector::<AccessorInfo>::end(&raw mut (*this).accessor_infos_);
        while GlobalHandleVector_Iterator_::<AccessorInfo>::op_ne(&raw const begin_1, end_1) {
            let info = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(GlobalHandleVector_Iterator_::<
                AccessorInfo,
            >::op_deref(&raw mut begin_1));
            AccessorInfo::RestoreCallbackRedirectionAfterDeserialization(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector_Iterator_::<AccessorInfo>::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = GlobalHandleVector::<InterceptorInfo>::begin(&raw mut (*this).interceptor_infos_);
        let end_2 = GlobalHandleVector::<InterceptorInfo>::end(&raw mut (*this).interceptor_infos_);
        while GlobalHandleVector_Iterator_::<InterceptorInfo>::op_ne(&raw const begin_2, end_2) {
            let info =
                DirectHandle::<InterceptorInfo>::internal_new_T_674_f08ef(GlobalHandleVector_Iterator_::<
                    InterceptorInfo,
                >::op_deref(&raw mut begin_2));
            InterceptorInfo::RestoreCallbackRedirectionAfterDeserialization(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector_Iterator_::<InterceptorInfo>::op_inc(&raw mut begin_2);
        }
        let mut begin_3 = GlobalHandleVector::<FunctionTemplateInfo>::begin(&raw mut (*this).function_template_infos_);
        let end_3 = GlobalHandleVector::<FunctionTemplateInfo>::end(&raw mut (*this).function_template_infos_);
        while GlobalHandleVector_Iterator_::<FunctionTemplateInfo>::op_ne(&raw const begin_3, end_3) {
            let info = DirectHandle::<FunctionTemplateInfo>::internal_new_T_674_f08ef(GlobalHandleVector_Iterator_::<
                FunctionTemplateInfo,
            >::op_deref(
                &raw mut begin_3
            ));
            FunctionTemplateInfo::RestoreCallbackRedirectionAfterDeserialization(
                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector_Iterator_::<FunctionTemplateInfo>::op_inc(&raw mut begin_3);
        }
        Serializer::OutputStatistics(this as *mut Serializer, c"StartupSerializer".as_ptr());
        GlobalHandleVector::<FunctionTemplateInfo>::dtor(&raw mut (*this).function_template_infos_);
        GlobalHandleVector::<InterceptorInfo>::dtor(&raw mut (*this).interceptor_infos_);
        GlobalHandleVector::<AccessorInfo>::dtor(&raw mut (*this).accessor_infos_);
        RootsSerializer::dtor(this as *mut RootsSerializer);
    }

    pub unsafe fn SerializeObjectImpl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        let raw = obj.internal_op_deref_const_34859();
        if RootsSerializer::IsRootAndHasBeenSerialized(this as *const RootsSerializer, raw)
            && Serializer::SerializeRoot(this as *mut Serializer, raw)
        {
            return;
        }
        if Serializer::SerializeReadOnlyObjectReference(
            this as *mut Serializer,
            obj.internal_op_deref_const_34859(),
            &raw mut (*this).base.base.sink_,
        ) {
            return;
        }
        if Self::SerializeUsingSharedHeapObjectCache(this, &raw mut (*this).base.base.sink_, obj) {
            return;
        }
        if Serializer::SerializeBackReference(this as *mut Serializer, obj.internal_op_deref_const_34859()) {
            return;
        }
        if IsAccessorInfo_Tagged_HeapObject(obj.internal_op_deref_const_34859()) {
            // Wipe external reference redirects in the accessor info.
            let info = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, AccessorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
            AccessorInfo::RemoveCallbackRedirectionForSerialization(
                info.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector::<AccessorInfo>::Push(
                &raw mut (*this).accessor_infos_,
                info.internal_op_deref_const_a21ff(),
            );
        } else if IsInterceptorInfo(obj.internal_op_deref_const_34859()) {
            // Wipe external reference redirects in the interceptor info.
            let info = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
            InterceptorInfo::RemoveCallbackRedirectionForSerialization(
                info.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector::<InterceptorInfo>::Push(
                &raw mut (*this).interceptor_infos_,
                info.internal_op_deref_const_a21ff(),
            );
        } else if IsFunctionTemplateInfo_Tagged_HeapObject(obj.internal_op_deref_const_34859()) {
            let info = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FunctionTemplateInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
            FunctionTemplateInfo::RemoveCallbackRedirectionForSerialization(
                info.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector::<FunctionTemplateInfo>::Push(
                &raw mut (*this).function_template_infos_,
                info.internal_op_deref_const_a21ff(),
            );
        } else if IsScript_Tagged_HeapObject(obj.internal_op_deref_const_34859())
            && Script::IsUserJavaScript(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, Script>(obj, SourceLocation::CurrentIfDebug())
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            )
        {
            Script::set_is_embedded(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, Script>(obj, SourceLocation::CurrentIfDebug())
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                true,
            );
        } else if IsSharedFunctionInfo_Tagged_HeapObject(obj.internal_op_deref_const_34859()) {
            // Clear inferred name for native functions.
            let shared = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SharedFunctionInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
            if !SharedFunctionInfo::IsSubjectToDebugging(shared.internal_op_arrow_const_e867b().op_arrow())
                && SharedFunctionInfo::HasUncompiledData(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
                )
            {
                UncompiledData::set_inferred_name(
                    SharedFunctionInfo::uncompiled_data(
                        shared.internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
                    )
                    .op_arrow(),
                    internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                        ReadOnlyRoots::new_Isolate_ptr(Serializer::isolate(this as *const Serializer)).empty_string(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        RootsSerializer::CheckRehashability(this as *mut RootsSerializer, obj.internal_op_deref_const_34859());
        // Object has not yet been serialized.  Serialize it here.
        let mut object_serializer =
            Serializer_ObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.base.sink_);
        let _object_serializer = rt::guard(&raw mut object_serializer);
        Serializer_ObjectSerializer::Serialize(&raw mut object_serializer, slot_type);
    }

    pub unsafe fn SerializeWeakReferencesAndDeferred(this: *mut Self) {
        // This comes right after serialization of the context snapshot, where we
        // add entries to the startup object cache of the startup snapshot. Add
        // one entry with 'undefined' to terminate the startup object cache.
        let mut undefined = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Serializer::isolate(this as *const Serializer))
                .undefined_value()
                .base
                .base
                .base,
        );
        RootVisitor::VisitRootPointer(
            this as *mut RootVisitor,
            root::kStartupObjectCache,
            std::ptr::null::<i8>(),
            FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut undefined as *mut TaggedImpl<1, usize>),
        );
        Heap::IterateWeakRoots(
            Isolate::heap(Serializer::isolate(this as *const Serializer)),
            this as *mut RootVisitor,
            EnumSet::<i32, i32> { bits_: 64, _of: std::marker::PhantomData },
        );
        Serializer::SerializeDeferredObjects(this as *mut Serializer);
        Serializer::OptimizeBackReferences(this as *mut Serializer);
        Serializer::Pad(this as *mut Serializer, 0);
    }

    /// Serialize the current state of the heap.  The order is:
    /// 1) Strong roots
    /// 2) Builtins and bytecode handlers
    /// 3) Startup object cache
    /// 4) Weak references (e.g. the string table)
    pub unsafe fn SerializeStrongReferences(
        this: *mut Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let isolate = Serializer::isolate(this as *const Serializer);
        // No active threads.
        rt::check!(
            ThreadManager::FirstThreadStateInUse(Isolate::thread_manager(isolate)).is_null(),
            V8_Fatal,
            c"(isolate->thread_manager()->FirstThreadStateInUse()) == nullptr"
        );
        let _sanitize_isolate = rt::scoped(SanitizeIsolateScope::new(
            isolate,
            Serializer::allow_active_isolate_for_testing(this as *const Serializer),
            *no_gc,
        ));
        // Visit smi roots and immortal immovables first to make sure they end up in
        // the first page.
        Heap::IterateSmiRoots(Isolate::heap(isolate), this as *mut RootVisitor);
        Heap::IterateRoots(
            Isolate::heap(isolate),
            this as *mut RootVisitor,
            EnumSet::<i32, i32> { bits_: 708, _of: std::marker::PhantomData },
            heap_iterate_roots_mode::kMainIsolate,
        );
    }
}

impl SerializedHandleChecker {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, contexts: *mut vector_Tagged_Context) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const SerializedHandleChecker_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).serialized_ = unordered_set_Tagged_Object_Hasher::new();
        (*this).ok_ = true;
        Self::AddToSet(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
                Heap::serialized_objects(Isolate::heap(isolate)),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        for context in rt::each(vector_Tagged_Context::begin(contexts).__i_, vector_Tagged_Context::end(contexts).__i_)
        {
            Self::AddToSet(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
                    Context::serialized_objects((*context).op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }
}

impl StartupSerializer {
    /// If |obj| can be serialized in the shared heap snapshot then add it to the
    /// shareable object cache if not already present and emits a
    /// SharedHeapObjectCache bytecode into |sink|. Returns whether this was
    /// successful.
    pub unsafe fn SerializeUsingSharedHeapObjectCache(
        this: *mut Self,
        sink: *mut SnapshotByteSink,
        obj: Handle<HeapObject>,
    ) -> bool {
        SharedHeapSerializer::SerializeUsingSharedHeapObjectCache((*this).shared_heap_serializer_, sink, obj)
    }

    /// Adds |obj| to the startup object object cache if not already present and
    /// emits a StartupObjectCache bytecode into |sink|.
    pub unsafe fn SerializeUsingStartupObjectCache(
        this: *mut Self,
        sink: *mut SnapshotByteSink,
        obj: Handle<HeapObject>,
    ) {
        let cache_index = RootsSerializer::SerializeInObjectCache(this as *mut RootsSerializer, obj);
        SnapshotByteSink::Put(sink, SerializerDeserializer::kStartupObjectCache, c"StartupObjectCache".as_ptr());
        SnapshotByteSink::PutUint30(sink, cache_index as u32, c"startup_object_cache_index".as_ptr());
    }

    /// The per-heap dirty FinalizationRegistry list is weak and not serialized. No
    /// JSFinalizationRegistries should be used during startup.
    pub unsafe fn CheckNoDirtyFinalizationRegistries(this: *mut Self) {
        let isolate = Serializer::isolate(this as *const Serializer);
        rt::check!(
            IsUndefined(Heap::dirty_js_finalization_registries_list(Isolate::heap(isolate))),
            V8_Fatal,
            c"IsUndefined(isolate->heap()->dirty_js_finalization_registries_list())"
        );
        rt::check!(
            IsUndefined(Heap::dirty_js_finalization_registries_list_tail(Isolate::heap(isolate))),
            V8_Fatal,
            c"IsUndefined( isolate->heap()->dirty_js_finalization_registries_list_tail())"
        );
    }
}

impl SerializedHandleChecker {
    pub unsafe fn AddToSet(this: *mut Self, serialized: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            serialized.op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..length {
            unordered_set_Tagged_Object_Hasher::insert_Tagged_Object_ref(
                &raw mut (*this).serialized_,
                &mut TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    serialized.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
            );
        }
    }

    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            'next: {
                if __Cr_op_ne_T_T_abc4b::<Tagged_Object, Tagged_Object>(
                    unordered_set_Tagged_Object_Hasher::find_Tagged_Object_ref(
                        &raw mut (*this).serialized_,
                        &p.op_deref(),
                    ),
                    unordered_set_Tagged_Object_Hasher::__Cr_end_58833(&raw mut (*this).serialized_),
                ) {
                    break 'next;
                }
                PrintF(c"%s handle not serialized: ".as_ptr(), rt::va!(RootVisitor::RootName(root)));
                Print(p.op_deref());
                PrintF(c"\n".as_ptr(), rt::va!());
                (*this).ok_ = false;
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    pub unsafe fn CheckGlobalAndEternalHandles(this: *mut Self) -> bool {
        GlobalHandles::IterateAllRoots(Isolate::global_handles((*this).isolate_), this as *mut RootVisitor);
        TracedHandles::Iterate(Isolate::traced_handles((*this).isolate_), this as *mut RootVisitor);
        EternalHandles::IterateAllRoots(Isolate::eternal_handles((*this).isolate_), this as *mut RootVisitor);
        (*this).ok_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupSerializer {
    pub base: RootsSerializer,
    pub shared_heap_serializer_: *mut SharedHeapSerializer,
    pub accessor_infos_: GlobalHandleVector<AccessorInfo>,
    pub interceptor_infos_: GlobalHandleVector<InterceptorInfo>,
    pub function_template_infos_: GlobalHandleVector<FunctionTemplateInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupSerializer_vtable {
    pub destroy: unsafe fn(*mut StartupSerializer),
    pub delete: unsafe fn(*mut StartupSerializer),
    pub VisitRootPointers: unsafe fn(*mut StartupSerializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut StartupSerializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut StartupSerializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut StartupSerializer, usize, usize),
    pub Synchronize: unsafe fn(*mut StartupSerializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const StartupSerializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut StartupSerializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut StartupSerializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut StartupSerializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const StartupSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut StartupSerializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut StartupSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for StartupSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartupSerializer) { StartupSerializer::dtor(this) }
}

pub static StartupSerializer_VTABLE: rt::Const<(rt::VTable<StartupSerializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StartupSerializer_vtable {
            destroy: StartupSerializer::dtor,
            delete: |p0| unsafe {
                StartupSerializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootsSerializer::VisitRootPointers(
                    p0 as *mut RootsSerializer,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootsSerializer::Synchronize(p0 as *mut RootsSerializer, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
            SerializeDeferredObject: |p0, p1| unsafe {
                Serializer::SerializeDeferredObject(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            SerializeObjectImpl: |p0, p1, p2| unsafe {
                StartupSerializer::SerializeObjectImpl(p0, rt::same_bytes(p1), p2)
            },
            MustBeDeferred: |p0, p1| unsafe { Serializer::MustBeDeferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
            SerializeSlicedStringsAsSequentialStrings: |p0| unsafe {
                Serializer::SerializeSlicedStringsAsSequentialStrings(p0 as *const Serializer)
            },
            trusted_serializer: |p0| unsafe { Serializer::trusted_serializer(p0 as *mut Serializer) },
            SerializeTrustedExternalReference: |p0, p1, p2| unsafe {
                Serializer::SerializeTrustedExternalReference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedHandleChecker {
    pub base: RootVisitor,
    pub isolate_: *mut Isolate,
    pub serialized_: unordered_set_Tagged_Object_Hasher,
    pub ok_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedHandleChecker_vtable {
    pub destroy: unsafe fn(*mut SerializedHandleChecker),
    pub delete: unsafe fn(*mut SerializedHandleChecker),
    pub VisitRootPointers: unsafe fn(*mut SerializedHandleChecker, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut SerializedHandleChecker, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut SerializedHandleChecker, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut SerializedHandleChecker, usize, usize),
    pub Synchronize: unsafe fn(*mut SerializedHandleChecker, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const SerializedHandleChecker) -> GarbageCollector,
}

impl rt::Destroy for SerializedHandleChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SerializedHandleChecker) { SerializedHandleChecker::dtor(this) }
}

pub static SerializedHandleChecker_VTABLE: rt::Const<(rt::VTable<SerializedHandleChecker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SerializedHandleChecker_vtable {
            destroy: SerializedHandleChecker::dtor,
            delete: |p0| unsafe {
                SerializedHandleChecker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                SerializedHandleChecker::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl SerializedHandleChecker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SerializedHandleChecker_VTABLE.0.0.slots as *const rt::Table;
        unordered_set_Tagged_Object_Hasher::__Cr_dtor_eee2f(&raw mut (*this).serialized_);
        RootVisitor::dtor(this as *mut RootVisitor);
    }
}
