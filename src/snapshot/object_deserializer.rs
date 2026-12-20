// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/object-deserializer.cc, src/snapshot/object-deserializer.h

use crate::lib::vector::VectorScriptHandleAllocator;
use crate::src::base::logging::{check, cmp_eq_impl_13, v8_fatal};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::snapshot::code_serializer::SerializedCodeData;
use crate::src::snapshot::deserializer::{
    Deserializer, SnapshotTrustLevel, deserializer_section_isolate, deserializer_section_local_isolate,
};
use crate::src::snapshot::snapshot_data::SerializedData;

/// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDeserializer {
    pub base: Deserializer<Isolate>,
}

impl ObjectDeserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Deserializer::<Isolate>::destroy(this as *mut Deserializer<Isolate>); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDeserializerVtable {
    pub destroy: unsafe fn(*mut ObjectDeserializer),
    pub delete: unsafe fn(*mut ObjectDeserializer),
    pub visit_root_pointers: unsafe fn(*mut ObjectDeserializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ObjectDeserializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ObjectDeserializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ObjectDeserializer, usize, usize),
    pub synchronize: unsafe fn(*mut ObjectDeserializer, u32),
    pub collector: unsafe fn(*const ObjectDeserializer) -> i32,
}

impl rt::Destroy for ObjectDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectDeserializer) { ObjectDeserializer::destroy(this) }
}

pub static OBJECT_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<ObjectDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectDeserializerVtable {
            destroy: ObjectDeserializer::destroy,
            delete: |p0| unsafe {
                ObjectDeserializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::visit_root_pointers::<V8FileLogger>(
                    p0 as *mut Deserializer<Isolate>,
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
                Deserializer::<Isolate>::synchronize(p0 as *mut Deserializer<Isolate>, SyncTag::sync_tag(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

/// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadObjectDeserializer {
    pub base: Deserializer<LocalIsolate>,
}

impl OffThreadObjectDeserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Deserializer::<LocalIsolate>::destroy(this as *mut Deserializer<LocalIsolate>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadObjectDeserializerVtable {
    pub destroy: unsafe fn(*mut OffThreadObjectDeserializer),
    pub delete: unsafe fn(*mut OffThreadObjectDeserializer),
    pub visit_root_pointers: unsafe fn(*mut OffThreadObjectDeserializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut OffThreadObjectDeserializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut OffThreadObjectDeserializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut OffThreadObjectDeserializer, usize, usize),
    pub synchronize: unsafe fn(*mut OffThreadObjectDeserializer, u32),
    pub collector: unsafe fn(*const OffThreadObjectDeserializer) -> i32,
}

impl rt::Destroy for OffThreadObjectDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OffThreadObjectDeserializer) { OffThreadObjectDeserializer::destroy(this) }
}

pub static OFF_THREAD_OBJECT_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<OffThreadObjectDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OffThreadObjectDeserializerVtable {
            destroy: OffThreadObjectDeserializer::destroy,
            delete: |p0| unsafe {
                OffThreadObjectDeserializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<LocalIsolate>::visit_root_pointers::<LocalLogger>(
                    p0 as *mut Deserializer<LocalIsolate>,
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
                Deserializer::<LocalIsolate>::synchronize(p0 as *mut Deserializer<LocalIsolate>, SyncTag::sync_tag(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl ObjectDeserializer {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, data: *const SerializedCodeData) {
        Deserializer::<Isolate>::construct(
            this as *mut Deserializer<Isolate>,
            isolate,
            SerializedCodeData::untrusted_payload(data),
            SerializedCodeData::trusted_payload(data),
            SerializedData::get_magic_number(data as *const SerializedData),
            /* deserializing_user_code */ true,
            /* can_rehash */ false,
            SnapshotTrustLevel::UntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const OBJECT_DESERIALIZER_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn deserialize_shared_function_info(
        isolate: *mut Isolate,
        data: *const SerializedCodeData,
        source: DirectHandle<String>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::object!(d = Self::construct(isolate, data));
        Deserializer::<Isolate>::add_attached_object(
            d as *mut Deserializer<Isolate>,
            DirectHandle::<HeapObject>::from_direct_handle(source),
        );
        let mut result = DirectHandle::<HeapObject>::new();
        if Self::deserialize(d).to_handle(&raw mut result) {
            MaybeDirectHandle::<SharedFunctionInfo>::from_direct_handle(cast::<
                DirectHandle<HeapObject>,
                DirectHandle<SharedFunctionInfo>,
                SharedFunctionInfo,
                HeapObject,
            >(result))
        } else {
            MaybeDirectHandle::<SharedFunctionInfo>::new()
        }
    }

    /// Deserialize an object graph. Fail gracefully.
    pub unsafe fn deserialize(this: *mut Self) -> MaybeDirectHandle<HeapObject> {
        rt::scoped!(
            HandleScope,
            scope = HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>))
        );
        let result =
            Deserializer::<Isolate>::deserialize_untrusted_section::<V8FileLogger>(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::deserialize_trusted_section::<V8FileLogger, { deserializer_section_isolate::TRUSTED }>(
            this as *mut Deserializer<Isolate>,
        );
        check!(
            Deserializer::<Isolate>::new_instruction_stream_objects(this as *const Deserializer<Isolate>).empty(),
            c"new_instruction_stream_objects().empty()"
        );
        check!(Deserializer::<Isolate>::new_maps(this as *const Deserializer<Isolate>).empty(), c"new_maps().empty()");
        Deserializer::<Isolate>::rehash(this as *mut Deserializer<Isolate>);
        Self::commit_post_processed_objects(this);
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape_heap_object(&raw mut scope, result))
    }

    pub unsafe fn commit_post_processed_objects(this: *mut Self) {
        let range = Deserializer::<Isolate>::new_scripts(this as *const Deserializer<Isolate>);
        for script in rt::values(range.begin(), range.end()) {
            // Assign a new script id to avoid collision.
            Script::set_id(
                script.arrow().arrow().arrow(),
                Isolate::get_next_script_id(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            );
            Deserializer::<Isolate>::log_script_events::<V8FileLogger>(
                this as *mut Deserializer<Isolate>,
                script.deref(),
            );
            // Add script to list.
            let mut list = Factory::script_list(Isolate::factory(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            )));
            list = WeakArrayList::add_to_end(
                Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
                list,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_script(script)),
            );
            Heap::set_root_script_list(
                Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
                TaggedObject::from_tagged_impl(list.deref().base.base),
            );
        }
        Deserializer::<Isolate>::post_process_exposed_trusted_objects(this as *mut Deserializer<Isolate>);
    }
}

impl OffThreadObjectDeserializer {
    pub unsafe fn construct(this: *mut Self, isolate: *mut LocalIsolate, data: *const SerializedCodeData) {
        Deserializer::<LocalIsolate>::construct(
            this as *mut Deserializer<LocalIsolate>,
            isolate,
            SerializedCodeData::untrusted_payload(data),
            SerializedCodeData::trusted_payload(data),
            SerializedData::get_magic_number(data as *const SerializedData),
            /* deserializing_user_code */ true,
            /* can_rehash */ false,
            SnapshotTrustLevel::UntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) =
            &raw const OFF_THREAD_OBJECT_DESERIALIZER_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn deserialize_shared_function_info(
        isolate: *mut LocalIsolate,
        data: *const SerializedCodeData,
        deserialized_scripts: *mut VectorScriptHandleAllocator,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::object!(d = Self::construct(isolate, data));
        // Attach the empty string as the source.
        Deserializer::<LocalIsolate>::add_attached_object(
            d as *mut Deserializer<LocalIsolate>,
            DirectHandle::<HeapObject>::from_handle_internalized_string(FactoryBase::<LocalFactory>::empty_string(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            )),
        );
        let mut result = DirectHandle::<HeapObject>::new();
        if !Self::deserialize(d, deserialized_scripts).to_handle(&raw mut result) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<
            DirectHandle<HeapObject>,
            DirectHandle<SharedFunctionInfo>,
            SharedFunctionInfo,
            HeapObject,
        >(result))
    }

    /// Deserialize an object graph. Fail gracefully.
    pub unsafe fn deserialize(
        this: *mut Self,
        deserialized_scripts: *mut VectorScriptHandleAllocator,
    ) -> MaybeDirectHandle<HeapObject> {
        rt::object!(
            scope = LocalHandleScope::construct(Deserializer::<LocalIsolate>::isolate(
                this as *const Deserializer<LocalIsolate>
            ))
        );
        let result = Deserializer::<LocalIsolate>::deserialize_untrusted_section::<LocalLogger>(
            this as *mut Deserializer<LocalIsolate>,
        );
        Deserializer::<LocalIsolate>::deserialize_trusted_section::<
            LocalLogger,
            { deserializer_section_local_isolate::TRUSTED },
        >(this as *mut Deserializer<LocalIsolate>);
        check!(
            Deserializer::<LocalIsolate>::new_instruction_stream_objects(this as *const Deserializer<LocalIsolate>)
                .empty(),
            c"new_instruction_stream_objects().empty()"
        );
        check!(
            Deserializer::<LocalIsolate>::new_maps(this as *const Deserializer<LocalIsolate>).empty(),
            c"new_maps().empty()"
        );
        Deserializer::<LocalIsolate>::rehash(this as *mut Deserializer<LocalIsolate>);
        Self::commit_post_processed_objects(this, deserialized_scripts);
        MaybeDirectHandle::from_direct_handle(LocalHandleScope::close_and_escape_heap_object(scope, result))
    }

    pub unsafe fn commit_post_processed_objects(
        this: *mut Self,
        deserialized_scripts: *mut VectorScriptHandleAllocator,
    ) {
        // TODO(leszeks): Figure out a better way of dealing with scripts.
        let _cmp = cmp_eq_impl_13::<usize, i32>(
            Deserializer::<LocalIsolate>::new_scripts(this as *const Deserializer<LocalIsolate>).size(),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"new_scripts().size() == 1");
        let range = Deserializer::<LocalIsolate>::new_scripts(this as *const Deserializer<LocalIsolate>);
        for script in rt::values(range.begin(), range.end()) {
            // Assign a new script id to avoid collision.
            Script::set_id(
                script.arrow().arrow().arrow(),
                LocalIsolate::get_next_script_id(Deserializer::<LocalIsolate>::isolate(
                    this as *const Deserializer<LocalIsolate>,
                )),
            );
            Deserializer::<LocalIsolate>::log_script_events::<LocalLogger>(
                this as *mut Deserializer<LocalIsolate>,
                script.deref(),
            );
            VectorScriptHandleAllocator::push_back_move_move(
                deserialized_scripts,
                LocalHeap::new_persistent_handle_object_direct_handle::<Script>(
                    LocalIsolate::heap(Deserializer::<LocalIsolate>::isolate(
                        this as *const Deserializer<LocalIsolate>,
                    )),
                    script,
                ),
            );
        }
        Deserializer::<LocalIsolate>::post_process_exposed_trusted_objects(this as *mut Deserializer<LocalIsolate>);
    }
}
