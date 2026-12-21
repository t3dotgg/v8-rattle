// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/startup-serializer.cc, src/snapshot/startup-serializer.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::unordered_set::UnorderedSetObject;
use crate::lib::vector::VectorContextTagged;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_null};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandleVector;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::heap::heap::{IterateRootsMode, SkipRoot};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info_heap_object, is_function_template_info_heap_object, is_interceptor_info,
    is_script_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::objects::{WriteBarrierMode, print};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::tagged::{Tagged, TaggedObject};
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
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::read_only_heap::ReadOnlyHeap, src::objects::heap_object::is_instruction_stream};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupSerializer {
    pub base: RootsSerializer,
    pub shared_heap_serializer: Ptr<SharedHeapSerializer>,
    pub accessor_infos: GlobalHandleVector<AccessorInfo>,
    pub interceptor_infos: GlobalHandleVector<InterceptorInfo>,
    pub function_template_infos: GlobalHandleVector<FunctionTemplateInfo>,
}

rt::derives!(StartupSerializer, base: RootsSerializer);

impl StartupSerializer {
    #[inline]
    pub unsafe fn serialize_read_only_pointers_as_raw_data(&self) -> bool { true }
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
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const StartupSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut StartupSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut StartupSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for StartupSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartupSerializer) { StartupSerializer::destroy(&*this) }
}

pub static STARTUP_SERIALIZER_VTABLE: rt::Const<(rt::VTable<StartupSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StartupSerializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootsSerializer).visit_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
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
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootsSerializer).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_deferred_object(rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                (*p0).serialize_object_impl(rt::same_bytes(p1), SerializerDeserializerSlotType::from_raw(p2))
            },
            must_be_deferred: |p0, p1| unsafe { Ptr::new(p0 as *mut Serializer).must_be_deferred(rt::same_bytes(p1)) },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_sliced_strings_as_sequential_strings()
            },
            serialize_read_only_pointers_as_raw_data: |p0| unsafe { (*p0).serialize_read_only_pointers_as_raw_data() },
            trusted_serializer: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Serializer).trusted_serializer_mut();
                p_.raw()
            },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedHandleChecker {
    pub base: RootVisitor,
    pub isolate: Ptr<Isolate>,
    pub serialized: UnorderedSetObject,
    pub ok: bool,
}

rt::derives!(SerializedHandleChecker, base: RootVisitor);

impl SerializedHandleChecker {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SERIALIZED_HANDLE_CHECKER_VTABLE));
        self.serialized.destroy();
        RootVisitor::destroy(self);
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
    unsafe fn destroy(this: *mut SerializedHandleChecker) { SerializedHandleChecker::destroy(&*this) }
}

pub static SERIALIZED_HANDLE_CHECKER_VTABLE: rt::Const<(rt::VTable<SerializedHandleCheckerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SerializedHandleCheckerVtable {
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
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

/// The isolate roots may not point at context-specific objects during
/// serialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizeIsolateScope {
    pub isolate: Ptr<Isolate>,
    pub feedback_vectors_for_profiling_tools: TaggedObject,
    pub detached_contexts: Tagged<WeakArrayList>,
}

impl SanitizeIsolateScope {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        allow_active_isolate_for_testing: bool,
        no_gc: DisallowGarbageCollection,
    ) -> Self {
        let this = Self {
            isolate,
            feedback_vectors_for_profiling_tools: isolate.heap_mut().feedback_vectors_for_profiling_tools(),
            detached_contexts: isolate.heap_mut().detached_contexts(),
        };
        isolate.set_feedback_vectors_for_profiling_tools(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        isolate.heap_mut().set_detached_contexts_2(Tagged::from_tagged_read_only(
            ReadOnlyRoots::from_isolate(isolate).empty_weak_array_list(),
        ));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Restore saved fields.
        self.isolate.set_feedback_vectors_for_profiling_tools(self.feedback_vectors_for_profiling_tools);
        self.isolate.heap_mut().set_detached_contexts_2(self.detached_contexts);
    }
}

impl rt::Destroy for SanitizeIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SanitizeIsolateScope) { SanitizeIsolateScope::destroy(&*this) }
}

impl StartupSerializer {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        flags: Flags<u32, u32, u32>,
        shared_heap_serializer: Ptr<SharedHeapSerializer>,
    ) {
        RootsSerializer::construct(self, isolate, flags, RootIndex::FIRST_STRONG_ROOT);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STARTUP_SERIALIZER_VTABLE));
        self.m().shared_heap_serializer = shared_heap_serializer;
        self.m().accessor_infos = GlobalHandleVector::<AccessorInfo>::new(isolate.heap_mut());
        self.m().interceptor_infos = GlobalHandleVector::<InterceptorInfo>::new(isolate.heap_mut());
        self.m().function_template_infos = GlobalHandleVector::<FunctionTemplateInfo>::new(isolate.heap_mut());
        self.initialize_code_address_map();
        // This serializes any external reference which don't encode to their own
        // index. This is so that the deserializer can verify that any entries that
        // were deduplicated during serialization are also deduplicated in the
        // deserializing binary.
        let table = isolate.external_reference_table();
        for i in 0..ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as u32 {
            let encoded_reference = self.encode_external_reference(table.address(i));
            if encoded_reference.index() != i {
                self.sink.put_uint30(i, c"expected reference index".p());
                self.sink.put_uint30(encoded_reference.index(), c"actual reference index".p());
            }
        }
        self.sink.put_uint30(
            ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as u32,
            c"end of deduplicated reference indices".p(),
        );
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STARTUP_SERIALIZER_VTABLE));
        // Restore redirections removed during serialization.
        let begin = self.accessor_infos.begin();
        let end = self.accessor_infos.end();
        while begin.ne(end) {
            let info = <DirectHandle<AccessorInfo>>::from_handle(begin.deref());
            info.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate()));
            begin.inc();
        }
        let begin_2 = self.interceptor_infos.begin();
        let end_2 = self.interceptor_infos.end();
        while begin_2.ne(end_2) {
            let info = <DirectHandle<InterceptorInfo>>::from_handle(begin_2.deref());
            info.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate()));
            begin_2.inc();
        }
        let begin_3 = self.function_template_infos.begin();
        let end_3 = self.function_template_infos.end();
        while begin_3.ne(end_3) {
            let info = <DirectHandle<FunctionTemplateInfo>>::from_handle(begin_3.deref());
            info.restore_callback_redirection_after_deserialization(IsolateForSandbox::from_isolate(self.isolate()));
            begin_3.inc();
        }
        self.output_statistics(c"StartupSerializer".p());
        self.function_template_infos.destroy();
        self.interceptor_infos.destroy();
        self.accessor_infos.destroy();
        RootsSerializer::destroy(self);
    }

    pub unsafe fn serialize_object_impl(&self, obj: Handle_2<HeapObject>, slot_type: SerializerDeserializerSlotType) {
        let raw = obj.deref_heap_object();
        rt::dcheck!(!is_instruction_stream(raw));
        if self.is_root_and_has_been_serialized(raw) && self.serialize_root(raw) {
            return;
        }
        if self.serialize_read_only_object_reference(obj.deref_heap_object(), self.sink.p()) {
            return;
        }
        if self.serialize_using_shared_heap_object_cache(self.sink.p(), obj) {
            return;
        }
        if self.serialize_back_reference(obj.deref_heap_object()) {
            return;
        }
        if is_accessor_info_heap_object(obj.deref_heap_object()) {
            // Wipe external reference redirects in the accessor info.
            let info = cast::<AccessorInfo, HeapObject, _, Handle_2<AccessorInfo>>(obj);
            info.remove_callback_redirection_for_serialization(IsolateForSandbox::from_isolate(self.isolate()));
            self.accessor_infos.push(info.deref());
        } else if is_interceptor_info(obj.deref_heap_object()) {
            // Wipe external reference redirects in the interceptor info.
            let info = cast::<InterceptorInfo, HeapObject, _, Handle_2<InterceptorInfo>>(obj);
            info.remove_callback_redirection_for_serialization(IsolateForSandbox::from_isolate(self.isolate()));
            self.interceptor_infos.push(info.deref());
        } else if is_function_template_info_heap_object(obj.deref_heap_object()) {
            let info = cast::<FunctionTemplateInfo, HeapObject, _, Handle_2<FunctionTemplateInfo>>(obj);
            info.remove_callback_redirection_for_serialization(IsolateForSandbox::from_isolate(self.isolate()));
            self.function_template_infos.push(info.deref());
        } else if is_script_heap_object(obj.deref_heap_object())
            && cast::<Script, HeapObject, _, Handle_2<Script>>(obj).is_user_java_script()
        {
            cast::<Script, HeapObject, _, Handle_2<Script>>(obj).set_is_embedded(true);
        } else if is_shared_function_info_heap_object(obj.deref_heap_object()) {
            // Clear inferred name for native functions.
            let shared = cast::<SharedFunctionInfo, HeapObject, _, Handle_2<SharedFunctionInfo>>(obj);
            if !shared.is_subject_to_debugging()
                && shared.has_uncompiled_data(IsolateForSandbox::from_isolate(self.isolate()))
            {
                shared.uncompiled_data(IsolateForSandbox::from_isolate(self.isolate())).set_inferred_name(
                    Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(self.isolate()).empty_string()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        self.check_rehashability(obj.deref_heap_object());
        // Object has not yet been serialized.  Serialize it here.
        rt::dcheck!(!ReadOnlyHeap::contains_heap_object(obj.deref_heap_object()));
        rt::scoped!(
            SerializerObjectSerializer,
            object_serializer = SerializerObjectSerializer::new(self.p().cast(), obj, self.sink.p())
        );
        object_serializer.serialize(slot_type);
    }

    pub unsafe fn serialize_weak_references_and_deferred(&self) {
        // This comes right after serialization of the context snapshot, where we
        // add entries to the startup object cache of the startup snapshot. Add
        // one entry with 'undefined' to terminate the startup object cache.
        let mut undefined = TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
        );
        self.visit_root_pointer(
            Root::StartupObjectCache,
            Ptr::null(),
            FullObjectSlot::with_object(undefined.p().cast()),
        );
        self.isolate()
            .heap_mut()
            .iterate_weak_roots(self.p().cast(), EnumSet::<SkipRoot, i32> { bits: 64, _of: PhantomData });
        self.serialize_deferred_objects();
        self.optimize_back_references();
        self.pad(0);
    }

    /// Serialize the current state of the heap.  The order is:
    /// 1) Strong roots
    /// 2) Builtins and bytecode handlers
    /// 3) Startup object cache
    /// 4) Weak references (e.g. the string table)
    pub unsafe fn serialize_strong_references(&self, no_gc: Ptr<DisallowGarbageCollection>) {
        let isolate = self.isolate();
        // No active threads.
        check_null!(
            isolate.thread_manager().first_thread_state_in_use(),
            c"(isolate->thread_manager()->FirstThreadStateInUse()) == nullptr"
        );
        let _sanitize_isolate =
            rt::scoped(SanitizeIsolateScope::new(isolate, self.allow_active_isolate_for_testing(), *no_gc));
        // Visit smi roots and immortal immovables first to make sure they end up in
        // the first page.
        isolate.heap_mut().iterate_smi_roots(self.p().cast());
        isolate.heap_mut().iterate_roots(
            self.p().cast(),
            EnumSet::<SkipRoot, i32> { bits: 708, _of: PhantomData },
            IterateRootsMode::MainIsolate,
        );
    }
}

impl SerializedHandleChecker {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, contexts: Ptr<VectorContextTagged>) {
        *self.p().cast::<RootVisitor>().m() = RootVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(SERIALIZED_HANDLE_CHECKER_VTABLE));
        self.m().isolate = isolate;
        self.m().serialized = UnorderedSetObject::new();
        self.m().ok = true;
        self.add_to_set(cast::<FixedArray, HeapObject, _, _>(isolate.heap_mut().serialized_objects()));
        for context in rt::each(contexts.begin_mut().__i, contexts.end_mut().__i) {
            self.add_to_set(cast::<FixedArray, HeapObject, _, _>(context.serialized_objects()));
        }
    }
}

impl StartupSerializer {
    /// If |obj| can be serialized in the shared heap snapshot then add it to the
    /// shareable object cache if not already present and emits a
    /// SharedHeapObjectCache bytecode into |sink|. Returns whether this was
    /// successful.
    pub unsafe fn serialize_using_shared_heap_object_cache(
        &self,
        sink: Ptr<SnapshotByteSink>,
        obj: Handle_2<HeapObject>,
    ) -> bool {
        self.shared_heap_serializer.serialize_using_shared_heap_object_cache(sink, obj)
    }

    /// Adds |obj| to the startup object object cache if not already present and
    /// emits a StartupObjectCache bytecode into |sink|.
    pub unsafe fn serialize_using_startup_object_cache(&self, sink: Ptr<SnapshotByteSink>, obj: Handle_2<HeapObject>) {
        let cache_index = self.serialize_in_object_cache(obj);
        sink.put(SerializerDeserializer::STARTUP_OBJECT_CACHE, c"StartupObjectCache".p());
        sink.put_uint30(cache_index as u32, c"startup_object_cache_index".p());
    }

    /// The per-heap dirty FinalizationRegistry list is weak and not serialized. No
    /// JSFinalizationRegistries should be used during startup.
    pub unsafe fn check_no_dirty_finalization_registries(&self) {
        let isolate = self.isolate();
        check!(
            is_undefined_object(isolate.heap_mut().dirty_js_finalization_registries_list()),
            c"IsUndefined(isolate->heap()->dirty_js_finalization_registries_list())"
        );
        check!(
            is_undefined_object(isolate.heap_mut().dirty_js_finalization_registries_list_tail()),
            c"IsUndefined( isolate->heap()->dirty_js_finalization_registries_list_tail())"
        );
    }
}

impl SerializedHandleChecker {
    pub unsafe fn add_to_set(&self, serialized: Tagged<FixedArray>) {
        let length = *Ptr::to(&mut serialized.ulength()).value_move();
        for i in 0..length {
            self.serialized.insert(Ptr::to(&mut serialized.get(i)));
        }
    }

    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            'next: {
                if ne_hash_const_iterator(self.serialized.find_mut(Ptr::to(&mut p.deref())), self.serialized.end_mut())
                {
                    break 'next;
                }
                printf(c"%s handle not serialized: ".p(), rt::va!(RootVisitor::root_name(root)));
                print(p.deref());
                printf(c"\n".p(), rt::va!());
                self.m().ok = false;
            }
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    pub unsafe fn check_global_and_eternal_handles(&self) -> bool {
        self.isolate.global_handles().iterate_all_roots(self.p().cast());
        self.isolate.traced_handles().iterate(self.p().cast());
        self.isolate.eternal_handles().iterate_all_roots(self.p().cast());
        self.ok
    }
}
