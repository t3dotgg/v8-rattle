// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/object-deserializer.cc, src/snapshot/object-deserializer.h

use std::ptr;
use crate::lib::vector::VectorScriptHandle;
use crate::src::base::logging::{check, check_eq_3};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::snapshot::code_serializer::SerializedCodeData;
use crate::src::snapshot::deserializer::{
    Deserializer, SnapshotTrustLevel, deserializer_section_isolate, deserializer_section_local_isolate,
};
use rt::{Place as _, Ptr, Text as _};

/// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDeserializer {
    pub base: Deserializer<Isolate>,
}

rt::derives!(ObjectDeserializer, base: Deserializer<Isolate>);

impl ObjectDeserializer {
    #[inline]
    pub unsafe fn destroy(&self) { Deserializer::<Isolate>::destroy(self); }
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
    unsafe fn destroy(this: *mut ObjectDeserializer) { ObjectDeserializer::destroy(&*this) }
}

pub static OBJECT_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<ObjectDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectDeserializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).visit_root_pointers(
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
            synchronize: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).synchronize(SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

/// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadObjectDeserializer {
    pub base: Deserializer<LocalIsolate>,
}

rt::derives!(OffThreadObjectDeserializer, base: Deserializer<LocalIsolate>);

impl OffThreadObjectDeserializer {
    #[inline]
    pub unsafe fn destroy(&self) { Deserializer::<LocalIsolate>::destroy(self); }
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
    unsafe fn destroy(this: *mut OffThreadObjectDeserializer) { OffThreadObjectDeserializer::destroy(&*this) }
}

pub static OFF_THREAD_OBJECT_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<OffThreadObjectDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OffThreadObjectDeserializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Deserializer<LocalIsolate>).visit_root_pointers(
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
            synchronize: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Deserializer<LocalIsolate>).synchronize(SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

impl ObjectDeserializer {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, data: Ptr<SerializedCodeData>) {
        Deserializer::<Isolate>::construct(
            self,
            isolate,
            data.untrusted_payload(),
            data.trusted_payload(),
            data.get_magic_number(),
            /* deserializing_user_code */ true,
            /* can_rehash */ false,
            SnapshotTrustLevel::UntrustedWithTrustedSection,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_DESERIALIZER_VTABLE));
    }

    pub unsafe fn deserialize_shared_function_info(
        isolate: Ptr<Isolate>,
        data: Ptr<SerializedCodeData>,
        source: DirectHandle<String>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::object!(d = Self::construct(isolate, data));
        d.add_attached_object(DirectHandle::from_direct_handle(source));
        let mut result = <DirectHandle<HeapObject>>::new();
        if d.deserialize().to_handle(result.p()) {
            MaybeDirectHandle::from_direct_handle(cast::<
                SharedFunctionInfo,
                HeapObject,
                _,
                DirectHandle<SharedFunctionInfo>,
            >(result))
        } else {
            MaybeDirectHandle::<SharedFunctionInfo>::new()
        }
    }

    /// Deserialize an object graph. Fail gracefully.
    pub unsafe fn deserialize(&self) -> MaybeDirectHandle<HeapObject> {
        // DCHECK(deserializing_user_code());
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate()));
        let result = self.deserialize_untrusted_section();
        self.deserialize_trusted_section::<{ deserializer_section_isolate::TRUSTED }>();
        check!(self.new_instruction_stream_objects().empty(), c"new_instruction_stream_objects().empty()");
        check!(self.new_maps().empty(), c"new_maps().empty()");
        self.rehash();
        self.commit_post_processed_objects();
        MaybeDirectHandle::from_direct_handle(scope.close_and_escape_direct_handle::<_, _, TaggedHeapObject>(result))
    }

    pub unsafe fn commit_post_processed_objects(&self) {
        let range = self.new_scripts();
        for script in rt::values(range.begin(), range.end()) {
            // Assign a new script id to avoid collision.
            script.set_id(self.isolate().get_next_script_id());
            self.log_script_events(script.deref());
            // Add script to list.
            let mut list = self.isolate().factory().script_list();
            list = WeakArrayList::add_to_end(
                self.isolate(),
                list,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_script(script)),
            );
            self.isolate().heap_mut().set_root_script_list(TaggedObject::from_tagged_impl(list.deref().base.base));
        }
        self.post_process_exposed_trusted_objects();
    }
}

impl OffThreadObjectDeserializer {
    pub unsafe fn construct(&self, isolate: Ptr<LocalIsolate>, data: Ptr<SerializedCodeData>) {
        Deserializer::<LocalIsolate>::construct(
            self,
            isolate,
            data.untrusted_payload(),
            data.trusted_payload(),
            data.get_magic_number(),
            /* deserializing_user_code */ true,
            /* can_rehash */ false,
            SnapshotTrustLevel::UntrustedWithTrustedSection,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OFF_THREAD_OBJECT_DESERIALIZER_VTABLE));
    }

    pub unsafe fn deserialize_shared_function_info(
        isolate: Ptr<LocalIsolate>,
        data: Ptr<SerializedCodeData>,
        deserialized_scripts: Ptr<VectorScriptHandle>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::object!(d = Self::construct(isolate, data));
        // Attach the empty string as the source.
        d.add_attached_object(DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()));
        let mut result = <DirectHandle<HeapObject>>::new();
        if !d.deserialize(deserialized_scripts).to_handle(result.p()) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(
            cast::<SharedFunctionInfo, HeapObject, _, DirectHandle<SharedFunctionInfo>>(result),
        )
    }

    /// Deserialize an object graph. Fail gracefully.
    pub unsafe fn deserialize(&self, deserialized_scripts: Ptr<VectorScriptHandle>) -> MaybeDirectHandle<HeapObject> {
        // DCHECK(deserializing_user_code());
        rt::object!(scope = LocalHandleScope::construct(self.isolate()));
        let result = self.deserialize_untrusted_section();
        self.deserialize_trusted_section::<{ deserializer_section_local_isolate::TRUSTED }>();
        check!(self.new_instruction_stream_objects().empty(), c"new_instruction_stream_objects().empty()");
        check!(self.new_maps().empty(), c"new_maps().empty()");
        self.rehash();
        self.commit_post_processed_objects(deserialized_scripts);
        MaybeDirectHandle::from_direct_handle(scope.close_and_escape_heap_object(result))
    }

    pub unsafe fn commit_post_processed_objects(&self, deserialized_scripts: Ptr<VectorScriptHandle>) {
        // TODO(leszeks): Figure out a better way of dealing with scripts.
        check_eq_3!(self.new_scripts().size(), 1, c"new_scripts().size() == 1");
        let range = self.new_scripts();
        for script in rt::values(range.begin(), range.end()) {
            // Assign a new script id to avoid collision.
            script.set_id(self.isolate().get_next_script_id());
            self.log_script_events(script.deref());
            deserialized_scripts
                .push_back_move(self.isolate().heap_mut().new_persistent_handle_object_direct_handle(script));
        }
        self.post_process_exposed_trusted_objects();
    }
}
