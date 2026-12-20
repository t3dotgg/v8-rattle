// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/object-deserializer.cc, src/snapshot/object-deserializer.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::GarbageCollector;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::copies::lib::__vector::vector::vector_Handle_Script;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle_HeapObject, DirectHandle_Object, DirectHandle_String_, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_HeapObject, MaybeDirectHandle_SharedFunctionInfo, MaybeObjectDirectHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_LocalFactory;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::casting::Cast_5d3e;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::snapshot::code_serializer::SerializedCodeData;
use crate::src::snapshot::deserializer::{
    Deserializer_Isolate, Deserializer_LocalIsolate, deserializer_isolate_snapshot_trust_level,
    deserializer_local_isolate_snapshot_trust_level,
};
use crate::src::snapshot::snapshot_data::SerializedData;

impl ObjectDeserializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: *const SerializedCodeData) {
        Deserializer_Isolate::ctor(
            this as *mut Deserializer_Isolate,
            isolate,
            SerializedCodeData::UntrustedPayload(data),
            SerializedCodeData::TrustedPayload(data),
            SerializedData::GetMagicNumber(data as *const SerializedData),
            true,
            false,
            deserializer_isolate_snapshot_trust_level::kUntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const ObjectDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn DeserializeSharedFunctionInfo(
        isolate: *mut Isolate,
        data: *const SerializedCodeData,
        source: DirectHandle_String_,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        rt::large!(d, Self);
        Self::ctor(d, isolate, data);
        let _d = rt::guard(d);
        Deserializer_Isolate::AddAttachedObject(
            d as *mut Deserializer_Isolate,
            DirectHandle_HeapObject::new_String__DirectHandle_String_(source),
        );
        let mut result = DirectHandle_HeapObject::new();
        if Self::Deserialize(d).ToHandle_HeapObject(&raw mut result) {
            MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(Cast_5d3e(
                result,
                SourceLocation::CurrentIfDebug(),
            ))
        } else {
            MaybeDirectHandle_SharedFunctionInfo::new()
        }
    }

    pub unsafe fn Deserialize(this: *mut Self) -> MaybeDirectHandle_HeapObject {
        let mut scope = HandleScope::new(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate));
        let _scope = rt::guard(&raw mut scope);
        let mut result = DirectHandle_HeapObject::new();
        result = Deserializer_Isolate::DeserializeUntrustedSection(this as *mut Deserializer_Isolate);
        Deserializer_Isolate::DeserializeTrustedSection(this as *mut Deserializer_Isolate);
        rt::check!(
            Deserializer_Isolate::new_instruction_stream_objects(this as *const Deserializer_Isolate).empty(),
            V8_Fatal,
            c"new_instruction_stream_objects().empty()"
        );
        rt::check!(
            Deserializer_Isolate::new_maps(this as *const Deserializer_Isolate).empty(),
            V8_Fatal,
            c"new_maps().empty()"
        );
        Deserializer_Isolate::Rehash(this as *mut Deserializer_Isolate);
        Self::CommitPostProcessedObjects(this);
        MaybeDirectHandle_HeapObject::new_HeapObject(HandleScope::CloseAndEscape_HeapObject_DirectHandle(
            &raw mut scope,
            result,
        ))
    }

    pub unsafe fn CommitPostProcessedObjects(this: *mut Self) {
        let range_1 = Deserializer_Isolate::new_scripts(this as *const Deserializer_Isolate);
        for script in rt::values(range_1.begin(), range_1.end()) {
            // Assign a new script id to avoid collision.
            Script::set_id(
                script.op_arrow().op_arrow().op_arrow(),
                Isolate::GetNextScriptId(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate)),
            );
            Deserializer_Isolate::LogScriptEvents(this as *mut Deserializer_Isolate, script.op_deref());
            // Add script to list.
            let mut list = Factory::script_list(Isolate::factory(Deserializer_Isolate::isolate(
                this as *const Deserializer_Isolate,
            )));
            list = WeakArrayList::AddToEnd(
                Deserializer_Isolate::isolate(this as *const Deserializer_Isolate),
                list,
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Script_DirectHandle_Script(script)),
            );
            Heap::SetRootScriptList(
                Isolate::heap(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate)),
                Tagged_Object::new_TaggedImpl_1_usize(list.op_deref().base.base),
            );
        }
        Deserializer_Isolate::PostProcessExposedTrustedObjects(this as *mut Deserializer_Isolate);
    }
}

impl OffThreadObjectDeserializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut LocalIsolate, data: *const SerializedCodeData) {
        Deserializer_LocalIsolate::ctor(
            this as *mut Deserializer_LocalIsolate,
            isolate,
            SerializedCodeData::UntrustedPayload(data),
            SerializedCodeData::TrustedPayload(data),
            SerializedData::GetMagicNumber(data as *const SerializedData),
            true,
            false,
            deserializer_local_isolate_snapshot_trust_level::kUntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const OffThreadObjectDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn DeserializeSharedFunctionInfo(
        isolate: *mut LocalIsolate,
        data: *const SerializedCodeData,
        deserialized_scripts: *mut vector_Handle_Script,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        rt::large!(d, Self);
        Self::ctor(d, isolate, data);
        let _d = rt::guard(d);
        // Attach the empty string as the source.
        Deserializer_LocalIsolate::AddAttachedObject(
            d as *mut Deserializer_LocalIsolate,
            DirectHandle_HeapObject::new_InternalizedString(FactoryBase_LocalFactory::empty_string(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            )),
        );
        let mut result = DirectHandle_HeapObject::new();
        if !Self::Deserialize(d, deserialized_scripts).ToHandle_HeapObject(&raw mut result) {
            return MaybeDirectHandle_SharedFunctionInfo::new();
        }
        MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(Cast_5d3e(
            result,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn Deserialize(
        this: *mut Self,
        deserialized_scripts: *mut vector_Handle_Script,
    ) -> MaybeDirectHandle_HeapObject {
        let mut scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(
            &raw mut scope,
            Deserializer_LocalIsolate::isolate(this as *const Deserializer_LocalIsolate),
        );
        let _scope = rt::guard(&raw mut scope);
        let mut result = DirectHandle_HeapObject::new();
        result = Deserializer_LocalIsolate::DeserializeUntrustedSection(this as *mut Deserializer_LocalIsolate);
        Deserializer_LocalIsolate::DeserializeTrustedSection(this as *mut Deserializer_LocalIsolate);
        rt::check!(
            Deserializer_LocalIsolate::new_instruction_stream_objects(this as *const Deserializer_LocalIsolate).empty(),
            V8_Fatal,
            c"new_instruction_stream_objects().empty()"
        );
        rt::check!(
            Deserializer_LocalIsolate::new_maps(this as *const Deserializer_LocalIsolate).empty(),
            V8_Fatal,
            c"new_maps().empty()"
        );
        Deserializer_LocalIsolate::Rehash(this as *mut Deserializer_LocalIsolate);
        Self::CommitPostProcessedObjects(this, deserialized_scripts);
        MaybeDirectHandle_HeapObject::new_HeapObject(LocalHandleScope::CloseAndEscape_HeapObject_DirectHandle(
            &raw mut scope,
            result,
        ))
    }

    pub unsafe fn CommitPostProcessedObjects(this: *mut Self, deserialized_scripts: *mut vector_Handle_Script) {
        let _cmp = CmpEQImpl_usize_i32(
            Deserializer_LocalIsolate::new_scripts(this as *const Deserializer_LocalIsolate).size(),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"new_scripts().size() == 1");
        let range_1 = Deserializer_LocalIsolate::new_scripts(this as *const Deserializer_LocalIsolate);
        for script in rt::values(range_1.begin(), range_1.end()) {
            // Assign a new script id to avoid collision.
            Script::set_id(
                script.op_arrow().op_arrow().op_arrow(),
                LocalIsolate::GetNextScriptId(Deserializer_LocalIsolate::isolate(
                    this as *const Deserializer_LocalIsolate,
                )),
            );
            Deserializer_LocalIsolate::LogScriptEvents(this as *mut Deserializer_LocalIsolate, script.op_deref());
            vector_Handle_Script::push_back(
                deserialized_scripts,
                &mut LocalHeap::NewPersistentHandle_Script_DirectHandle(
                    LocalIsolate::heap(Deserializer_LocalIsolate::isolate(this as *const Deserializer_LocalIsolate)),
                    script,
                ),
            );
        }
        Deserializer_LocalIsolate::PostProcessExposedTrustedObjects(this as *mut Deserializer_LocalIsolate);
    }
}

// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDeserializer {
    pub base: Deserializer_Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDeserializer_vtable {
    pub destroy: unsafe fn(*mut ObjectDeserializer),
    pub delete: unsafe fn(*mut ObjectDeserializer),
    pub VisitRootPointers: unsafe fn(*mut ObjectDeserializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ObjectDeserializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ObjectDeserializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ObjectDeserializer, usize, usize),
    pub Synchronize: unsafe fn(*mut ObjectDeserializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ObjectDeserializer) -> GarbageCollector,
}

impl rt::Destroy for ObjectDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectDeserializer) { ObjectDeserializer::dtor(this) }
}

pub static ObjectDeserializer_VTABLE: rt::Const<(rt::VTable<ObjectDeserializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectDeserializer_vtable {
            destroy: ObjectDeserializer::dtor,
            delete: |p0| unsafe {
                ObjectDeserializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer_Isolate::VisitRootPointers(
                    p0 as *mut Deserializer_Isolate,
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
            Synchronize: |p0, p1| unsafe { Deserializer_Isolate::Synchronize(p0 as *mut Deserializer_Isolate, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl ObjectDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Deserializer_Isolate::dtor(this as *mut Deserializer_Isolate); }
}

// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadObjectDeserializer {
    pub base: Deserializer_LocalIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadObjectDeserializer_vtable {
    pub destroy: unsafe fn(*mut OffThreadObjectDeserializer),
    pub delete: unsafe fn(*mut OffThreadObjectDeserializer),
    pub VisitRootPointers: unsafe fn(*mut OffThreadObjectDeserializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut OffThreadObjectDeserializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut OffThreadObjectDeserializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut OffThreadObjectDeserializer, usize, usize),
    pub Synchronize: unsafe fn(*mut OffThreadObjectDeserializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const OffThreadObjectDeserializer) -> GarbageCollector,
}

impl rt::Destroy for OffThreadObjectDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut OffThreadObjectDeserializer) { OffThreadObjectDeserializer::dtor(this) }
}

pub static OffThreadObjectDeserializer_VTABLE: rt::Const<(rt::VTable<OffThreadObjectDeserializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OffThreadObjectDeserializer_vtable {
            destroy: OffThreadObjectDeserializer::dtor,
            delete: |p0| unsafe {
                OffThreadObjectDeserializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer_LocalIsolate::VisitRootPointers(
                    p0 as *mut Deserializer_LocalIsolate,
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
            Synchronize: |p0, p1| unsafe {
                Deserializer_LocalIsolate::Synchronize(p0 as *mut Deserializer_LocalIsolate, p1)
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl OffThreadObjectDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Deserializer_LocalIsolate::dtor(this as *mut Deserializer_LocalIsolate); }
}
