// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/startup-serializer.cc, src/snapshot/startup-serializer.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::unordered_set::UnorderedSetObject;
use crate::lib::vector::VectorContextTaggedAllocator;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::logging::{check, check_null};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::v8threads::ThreadManager;
use crate::src::handles::global_handles::{EternalHandles, GlobalHandleVector, GlobalHandleVectorIterator, GlobalHandles};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::heap::{Heap, IterateRootsMode, SkipRoot};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info_heap_object, is_function_template_info_heap_object, is_interceptor_info,
    is_script_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::objects::{Object, WriteBarrierMode, print};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, UncompiledData};
use crate::src::objects::slots::{FullObjectSlot, SlotBaseFullObjectSlot};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::{Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializerSlotType};
use crate::src::snapshot::shared_heap_serializer::SharedHeapSerializer;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::utils::print_f;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupSerializer {
    pub base: RootsSerializer,
    pub shared_heap_serializer: *mut SharedHeapSerializer,
    pub accessor_infos: GlobalHandleVector<AccessorInfo>,
    pub interceptor_infos: GlobalHandleVector<InterceptorInfo>,
    pub function_template_infos: GlobalHandleVector<FunctionTemplateInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupSerializerVtable {
    pub destroy: unsafe fn(*mut StartupSerializer),
    pub delete: unsafe fn(*mut StartupSerializer),
    pub visit_root_pointers: unsafe fn(*mut StartupSerializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut StartupSerializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut StartupSerializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut StartupSerializer, usize, usize),
    pub synchronize: unsafe fn(*mut StartupSerializer, u32),
    pub collector: unsafe fn(*const StartupSerializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut StartupSerializer, usize),
    pub serialize_object_impl: unsafe fn(*mut StartupSerializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut StartupSerializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const StartupSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut StartupSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut StartupSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for StartupSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartupSerializer) { StartupSerializer::destroy(this) }
}

pub static STARTUP_SERIALIZER_VTABLE: rt::Const<(rt::VTable<StartupSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StartupSerializerVtable {
            destroy: StartupSerializer::destroy,
            delete: |p0| unsafe {
                StartupSerializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootsSerializer::visit_root_pointers(
                    p0 as *mut RootsSerializer,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                RootsSerializer::synchronize(p0 as *mut RootsSerializer, SyncTag::sync_tag(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Serializer::serialize_deferred_object(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                StartupSerializer::serialize_object_impl(
                    p0,
                    rt::same_bytes(p1),
                    SerializerDeserializerSlotType::slot_type(p2),
                )
            },
            must_be_deferred: |p0, p1| unsafe {
                Serializer::must_be_deferred(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Serializer::serialize_sliced_strings_as_sequential_strings(p0 as *const Serializer)
            },
            trusted_serializer: |p0| unsafe { Serializer::trusted_serializer(p0 as *mut Serializer) },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Serializer::serialize_trusted_external_reference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedHandleChecker {
    pub base: RootVisitor,
    pub isolate: *mut Isolate,
    pub serialized: UnorderedSetObject,
    pub ok: bool,
}

impl SerializedHandleChecker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SERIALIZED_HANDLE_CHECKER_VTABLE.0.0.slots as *const rt::Table;
        UnorderedSetObject::destroy(&raw mut (*this).serialized);
        RootVisitor::destroy(this as *mut RootVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedHandleCheckerVtable {
    pub destroy: unsafe fn(*mut SerializedHandleChecker),
    pub delete: unsafe fn(*mut SerializedHandleChecker),
    pub visit_root_pointers: unsafe fn(*mut SerializedHandleChecker, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut SerializedHandleChecker, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut SerializedHandleChecker, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut SerializedHandleChecker, usize, usize),
    pub synchronize: unsafe fn(*mut SerializedHandleChecker, u32),
    pub collector: unsafe fn(*const SerializedHandleChecker) -> i32,
}

impl rt::Destroy for SerializedHandleChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SerializedHandleChecker) { SerializedHandleChecker::destroy(this) }
}

pub static SERIALIZED_HANDLE_CHECKER_VTABLE: rt::Const<(rt::VTable<SerializedHandleCheckerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SerializedHandleCheckerVtable {
            destroy: SerializedHandleChecker::destroy,
            delete: |p0| unsafe {
                SerializedHandleChecker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                SerializedHandleChecker::visit_root_pointers(
                    p0,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::sync_tag(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

/// The isolate roots may not point at context-specific objects during
/// serialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeIsolateScope {
    pub isolate: *mut Isolate,
    pub feedback_vectors_for_profiling_tools: TaggedObject,
    pub detached_contexts: Tagged<WeakArrayList>,
}

impl SanitizeIsolateScope {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        allow_active_isolate_for_testing: bool,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) -> Self {
        let this = Self {
            isolate,
            feedback_vectors_for_profiling_tools: Heap::feedback_vectors_for_profiling_tools(Isolate::heap(isolate)),
            detached_contexts: Heap::detached_contexts(Isolate::heap(isolate)),
        };
        Isolate::set_feedback_vectors_for_profiling_tools(
            isolate,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
        );
        Heap::set_detached_contexts_2(
            Isolate::heap(isolate),
            <Tagged<WeakArrayList>>::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).empty_weak_array_list(),
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Restore saved fields.
        Isolate::set_feedback_vectors_for_profiling_tools(
            (*this).isolate,
            (*this).feedback_vectors_for_profiling_tools,
        );
        Heap::set_detached_contexts_2(Isolate::heap((*this).isolate), (*this).detached_contexts);
    }
}

impl rt::Destroy for SanitizeIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SanitizeIsolateScope) { SanitizeIsolateScope::destroy(this) }
}

impl StartupSerializer {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: FlagsFooEnum,
        shared_heap_serializer: *mut SharedHeapSerializer,
    ) {
        RootsSerializer::construct(this as *mut RootsSerializer, isolate, flags, RootIndex::FirstStrongRoot);
        *(this as *mut *const rt::Table) = &raw const STARTUP_SERIALIZER_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_heap_serializer = shared_heap_serializer;
        (*this).accessor_infos = GlobalHandleVector::<AccessorInfo>::new(Isolate::heap(isolate));
        (*this).interceptor_infos = GlobalHandleVector::<InterceptorInfo>::new(Isolate::heap(isolate));
        (*this).function_template_infos = GlobalHandleVector::<FunctionTemplateInfo>::new(Isolate::heap(isolate));
        Serializer::initialize_code_address_map(this as *mut Serializer);
        // This serializes any external reference which don't encode to their own
        // index. This is so that the deserializer can verify that any entries that
        // were deduplicated during serialization are also deduplicated in the
        // deserializing binary.
        let table = Isolate::external_reference_table(isolate);
        for i in 0..ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as u32 {
            let encoded_reference = Serializer::encode_external_reference(
                this as *mut Serializer,
                ExternalReferenceTable::address(table, i),
            );
            if encoded_reference.index() != i {
                SnapshotByteSink::put_uint30(&raw mut (*this).base.base.sink, i, c"expected reference index".as_ptr());
                SnapshotByteSink::put_uint30(
                    &raw mut (*this).base.base.sink,
                    encoded_reference.index(),
                    c"actual reference index".as_ptr(),
                );
            }
        }
        SnapshotByteSink::put_uint30(
            &raw mut (*this).base.base.sink,
            ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as u32,
            c"end of deduplicated reference indices".as_ptr(),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const STARTUP_SERIALIZER_VTABLE.0.0.slots as *const rt::Table;
        // Restore redirections removed during serialization.
        let mut begin = GlobalHandleVector::<AccessorInfo>::begin(&raw mut (*this).accessor_infos);
        let end = GlobalHandleVector::<AccessorInfo>::end(&raw mut (*this).accessor_infos);
        while GlobalHandleVectorIterator::<AccessorInfo>::ne(&raw const begin, end) {
            let info = DirectHandle::<AccessorInfo>::from_handle(GlobalHandleVectorIterator::<AccessorInfo>::deref(
                &raw mut begin,
            ));
            AccessorInfo::restore_callback_redirection_after_deserialization(
                info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVectorIterator::<AccessorInfo>::inc(&raw mut begin);
        }
        let mut begin_2 = GlobalHandleVector::<InterceptorInfo>::begin(&raw mut (*this).interceptor_infos);
        let end_2 = GlobalHandleVector::<InterceptorInfo>::end(&raw mut (*this).interceptor_infos);
        while GlobalHandleVectorIterator::<InterceptorInfo>::ne(&raw const begin_2, end_2) {
            let info = DirectHandle::<InterceptorInfo>::from_handle(
                GlobalHandleVectorIterator::<InterceptorInfo>::deref(&raw mut begin_2),
            );
            InterceptorInfo::restore_callback_redirection_after_deserialization(
                info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVectorIterator::<InterceptorInfo>::inc(&raw mut begin_2);
        }
        let mut begin_3 = GlobalHandleVector::<FunctionTemplateInfo>::begin(&raw mut (*this).function_template_infos);
        let end_3 = GlobalHandleVector::<FunctionTemplateInfo>::end(&raw mut (*this).function_template_infos);
        while GlobalHandleVectorIterator::<FunctionTemplateInfo>::ne(&raw const begin_3, end_3) {
            let info = DirectHandle::<FunctionTemplateInfo>::from_handle(GlobalHandleVectorIterator::<
                FunctionTemplateInfo,
            >::deref(&raw mut begin_3));
            FunctionTemplateInfo::restore_callback_redirection_after_deserialization(
                info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVectorIterator::<FunctionTemplateInfo>::inc(&raw mut begin_3);
        }
        Serializer::output_statistics(this as *mut Serializer, c"StartupSerializer".as_ptr());
        GlobalHandleVector::<FunctionTemplateInfo>::destroy(&raw mut (*this).function_template_infos);
        GlobalHandleVector::<InterceptorInfo>::destroy(&raw mut (*this).interceptor_infos);
        GlobalHandleVector::<AccessorInfo>::destroy(&raw mut (*this).accessor_infos);
        RootsSerializer::destroy(this as *mut RootsSerializer);
    }

    pub unsafe fn serialize_object_impl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        let raw = obj.deref_heap_object();
        if RootsSerializer::is_root_and_has_been_serialized(this as *const RootsSerializer, raw)
            && Serializer::serialize_root(this as *mut Serializer, raw)
        {
            return;
        }
        if Serializer::serialize_read_only_object_reference(
            this as *mut Serializer,
            obj.deref_heap_object(),
            &raw mut (*this).base.base.sink,
        ) {
            return;
        }
        if Self::serialize_using_shared_heap_object_cache(this, &raw mut (*this).base.base.sink, obj) {
            return;
        }
        if Serializer::serialize_back_reference(this as *mut Serializer, obj.deref_heap_object()) {
            return;
        }
        if is_accessor_info_heap_object(obj.deref_heap_object()) {
            // Wipe external reference redirects in the accessor info.
            let info = cast::<Handle<HeapObject>, Handle<AccessorInfo>, AccessorInfo, HeapObject>(obj);
            AccessorInfo::remove_callback_redirection_for_serialization(
                info.arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector::<AccessorInfo>::push(&raw mut (*this).accessor_infos, info.deref());
        } else if is_interceptor_info(obj.deref_heap_object()) {
            // Wipe external reference redirects in the interceptor info.
            let info = cast::<Handle<HeapObject>, Handle<InterceptorInfo>, InterceptorInfo, HeapObject>(obj);
            InterceptorInfo::remove_callback_redirection_for_serialization(
                info.arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector::<InterceptorInfo>::push(&raw mut (*this).interceptor_infos, info.deref());
        } else if is_function_template_info_heap_object(obj.deref_heap_object()) {
            let info = cast::<Handle<HeapObject>, Handle<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(obj);
            FunctionTemplateInfo::remove_callback_redirection_for_serialization(
                info.arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
            );
            GlobalHandleVector::<FunctionTemplateInfo>::push(&raw mut (*this).function_template_infos, info.deref());
        } else if is_script_heap_object(obj.deref_heap_object())
            && Script::is_user_java_script(
                cast::<Handle<HeapObject>, Handle<Script>, Script, HeapObject>(obj).arrow().arrow(),
            )
        {
            Script::set_is_embedded(
                cast::<Handle<HeapObject>, Handle<Script>, Script, HeapObject>(obj).arrow().arrow(),
                true,
            );
        } else if is_shared_function_info_heap_object(obj.deref_heap_object()) {
            // Clear inferred name for native functions.
            let shared = cast::<Handle<HeapObject>, Handle<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj);
            if !SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow())
                && SharedFunctionInfo::has_uncompiled_data(
                    shared.arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
                )
            {
                UncompiledData::set_inferred_name(
                    SharedFunctionInfo::uncompiled_data(
                        shared.arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>(Serializer::isolate(this as *const Serializer)),
                    )
                    .arrow(),
                    <Tagged<String>>::from_tagged_internalized_string(
                        ReadOnlyRoots::from_isolate(Serializer::isolate(this as *const Serializer)).empty_string(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        RootsSerializer::check_rehashability(this as *mut RootsSerializer, obj.deref_heap_object());
        // Object has not yet been serialized.  Serialize it here.
        rt::scoped!(
            SerializerObjectSerializer,
            object_serializer =
                SerializerObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.base.sink)
        );
        SerializerObjectSerializer::serialize(&raw mut object_serializer, slot_type);
    }

    pub unsafe fn serialize_weak_references_and_deferred(this: *mut Self) {
        // This comes right after serialization of the context snapshot, where we
        // add entries to the startup object cache of the startup snapshot. Add
        // one entry with 'undefined' to terminate the startup object cache.
        let mut undefined = TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(Serializer::isolate(this as *const Serializer))
                .undefined_value()
                .base
                .base
                .base,
        );
        RootVisitor::visit_root_pointer(
            this as *mut RootVisitor,
            Root::StartupObjectCache,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_object(
                &raw mut undefined as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
        );
        Heap::iterate_weak_roots(
            Isolate::heap(Serializer::isolate(this as *const Serializer)),
            this as *mut RootVisitor,
            EnumSet::<SkipRoot, i32> { bits: 64, _of: std::marker::PhantomData },
        );
        Serializer::serialize_deferred_objects(this as *mut Serializer);
        Serializer::optimize_back_references(this as *mut Serializer);
        Serializer::pad(this as *mut Serializer, 0);
    }

    /// Serialize the current state of the heap.  The order is:
    /// 1) Strong roots
    /// 2) Builtins and bytecode handlers
    /// 3) Startup object cache
    /// 4) Weak references (e.g. the string table)
    pub unsafe fn serialize_strong_references(this: *mut Self, no_gc: *const PerThreadAssertScopeEmpty<false>) {
        let isolate = Serializer::isolate(this as *const Serializer);
        // No active threads.
        check_null!(
            ThreadManager::first_thread_state_in_use(Isolate::thread_manager(isolate)),
            c"(isolate->thread_manager()->FirstThreadStateInUse()) == nullptr"
        );
        let _sanitize_isolate = rt::scoped(SanitizeIsolateScope::new(
            isolate,
            Serializer::allow_active_isolate_for_testing(this as *const Serializer),
            *no_gc,
        ));
        // Visit smi roots and immortal immovables first to make sure they end up in
        // the first page.
        Heap::iterate_smi_roots(Isolate::heap(isolate), this as *mut RootVisitor);
        Heap::iterate_roots(
            Isolate::heap(isolate),
            this as *mut RootVisitor,
            EnumSet::<SkipRoot, i32> { bits: 708, _of: std::marker::PhantomData },
            IterateRootsMode::MainIsolate,
        );
    }
}

impl SerializedHandleChecker {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, contexts: *mut VectorContextTaggedAllocator) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const SERIALIZED_HANDLE_CHECKER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).serialized = UnorderedSetObject::new();
        (*this).ok = true;
        Self::add_to_set(
            this,
            cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(Heap::serialized_objects(
                Isolate::heap(isolate),
            )),
        );
        for context in
            rt::each(VectorContextTaggedAllocator::begin(contexts).__i, VectorContextTaggedAllocator::end(contexts).__i)
        {
            Self::add_to_set(
                this,
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(Context::serialized_objects(
                    (*context).arrow(),
                )),
            );
        }
    }
}

impl StartupSerializer {
    /// If |obj| can be serialized in the shared heap snapshot then add it to the
    /// shareable object cache if not already present and emits a
    /// SharedHeapObjectCache bytecode into |sink|. Returns whether this was
    /// successful.
    pub unsafe fn serialize_using_shared_heap_object_cache(
        this: *mut Self,
        sink: *mut SnapshotByteSink,
        obj: Handle<HeapObject>,
    ) -> bool {
        SharedHeapSerializer::serialize_using_shared_heap_object_cache((*this).shared_heap_serializer, sink, obj)
    }

    /// Adds |obj| to the startup object object cache if not already present and
    /// emits a StartupObjectCache bytecode into |sink|.
    pub unsafe fn serialize_using_startup_object_cache(
        this: *mut Self,
        sink: *mut SnapshotByteSink,
        obj: Handle<HeapObject>,
    ) {
        let cache_index = RootsSerializer::serialize_in_object_cache(this as *mut RootsSerializer, obj);
        SnapshotByteSink::put(sink, SerializerDeserializer::STARTUP_OBJECT_CACHE, c"StartupObjectCache".as_ptr());
        SnapshotByteSink::put_uint30(sink, cache_index as u32, c"startup_object_cache_index".as_ptr());
    }

    /// The per-heap dirty FinalizationRegistry list is weak and not serialized. No
    /// JSFinalizationRegistries should be used during startup.
    pub unsafe fn check_no_dirty_finalization_registries(this: *mut Self) {
        let isolate = Serializer::isolate(this as *const Serializer);
        check!(
            is_undefined_object(Heap::dirty_js_finalization_registries_list(Isolate::heap(isolate))),
            c"IsUndefined(isolate->heap()->dirty_js_finalization_registries_list())"
        );
        check!(
            is_undefined_object(Heap::dirty_js_finalization_registries_list_tail(Isolate::heap(isolate))),
            c"IsUndefined( isolate->heap()->dirty_js_finalization_registries_list_tail())"
        );
    }
}

impl SerializedHandleChecker {
    pub unsafe fn add_to_set(this: *mut Self, serialized: Tagged<FixedArray>) {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            serialized.arrow() as *const FixedArrayBase
        ));
        for i in 0..length {
            UnorderedSetObject::insert(
                &raw mut (*this).serialized,
                &mut <TaggedArrayBase<FixedArray, Object>>::get(
                    serialized.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
            );
        }
    }

    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            'next: {
                if ne_hash_const_iterator::<TaggedObject, TaggedObject>(
                    UnorderedSetObject::find(&raw mut (*this).serialized, &p.deref()),
                    UnorderedSetObject::end(&raw mut (*this).serialized),
                ) {
                    break 'next;
                }
                print_f(c"%s handle not serialized: ".as_ptr(), rt::va!(RootVisitor::root_name(root)));
                print(p.deref());
                print_f(c"\n".as_ptr(), rt::va!());
                (*this).ok = false;
            }
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    pub unsafe fn check_global_and_eternal_handles(this: *mut Self) -> bool {
        GlobalHandles::iterate_all_roots(Isolate::global_handles((*this).isolate), this as *mut RootVisitor);
        TracedHandles::iterate(Isolate::traced_handles((*this).isolate), this as *mut RootVisitor);
        EternalHandles::iterate_all_roots(Isolate::eternal_handles((*this).isolate), this as *mut RootVisitor);
        (*this).ok
    }
}
