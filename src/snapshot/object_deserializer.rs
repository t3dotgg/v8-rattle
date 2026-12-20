// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/object-deserializer.cc, src/snapshot/object-deserializer.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::vector_Handle_Script;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::GarbageCollector;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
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
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::snapshot::code_serializer::SerializedCodeData;
use crate::src::snapshot::deserializer::{Deserializer, deserializer_snapshot_trust_level};
use crate::src::snapshot::snapshot_data::SerializedData;

impl ObjectDeserializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: *const SerializedCodeData) {
        Deserializer::<Isolate>::ctor(
            this as *mut Deserializer<Isolate>,
            isolate,
            SerializedCodeData::UntrustedPayload(data),
            SerializedCodeData::TrustedPayload(data),
            SerializedData::GetMagicNumber(data as *const SerializedData),
            /* deserializing_user_code */ true,
            /* can_rehash */ false,
            deserializer_snapshot_trust_level::kUntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const ObjectDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn DeserializeSharedFunctionInfo(
        isolate: *mut Isolate,
        data: *const SerializedCodeData,
        source: DirectHandle<String_>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::local!(d, Self);
        Self::ctor(d, isolate, data);
        let _d = rt::guard(d);
        Deserializer::<Isolate>::AddAttachedObject(
            d as *mut Deserializer<Isolate>,
            DirectHandle::<HeapObject>::new_T_669::<String_>(source),
        );
        let mut result = DirectHandle::<HeapObject>::new();
        if Self::Deserialize(d).internal_ToHandle_T_const_282_87837(&raw mut result) {
            MaybeDirectHandle::<SharedFunctionInfo>::new_T_259::<SharedFunctionInfo>(
                internal_Cast_T_SourceLocation_520_cef79::<HeapObject, SharedFunctionInfo>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else {
            MaybeDirectHandle::<SharedFunctionInfo>::new()
        }
    }

    /// Deserialize an object graph. Fail gracefully.
    pub unsafe fn Deserialize(this: *mut Self) -> MaybeDirectHandle<HeapObject> {
        let mut scope = HandleScope::new(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>));
        let _scope = rt::guard(&raw mut scope);
        let result =
            Deserializer::<Isolate>::internal_DeserializeUntrustedSection_200c6(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::internal_DeserializeTrustedSection_35061(this as *mut Deserializer<Isolate>);
        rt::check!(
            Deserializer::<Isolate>::new_instruction_stream_objects(this as *const Deserializer<Isolate>).empty(),
            V8_Fatal,
            c"new_instruction_stream_objects().empty()"
        );
        rt::check!(
            Deserializer::<Isolate>::new_maps(this as *const Deserializer<Isolate>).empty(),
            V8_Fatal,
            c"new_maps().empty()"
        );
        Deserializer::<Isolate>::internal_Rehash_dc94b(this as *mut Deserializer<Isolate>);
        Self::CommitPostProcessedObjects(this);
        MaybeDirectHandle::<HeapObject>::new_T_259::<HeapObject>(HandleScope::CloseAndEscape_HeapObject_DirectHandle(
            &raw mut scope,
            result,
        ))
    }

    pub unsafe fn CommitPostProcessedObjects(this: *mut Self) {
        let range_1 = Deserializer::<Isolate>::new_scripts(this as *const Deserializer<Isolate>);
        for script in rt::values(range_1.begin(), range_1.end()) {
            // Assign a new script id to avoid collision.
            Script::set_id(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Isolate::GetNextScriptId(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
            );
            Deserializer::<Isolate>::internal_LogScriptEvents_Tagged_Script_263f5(
                this as *mut Deserializer<Isolate>,
                script.internal_op_deref_const_6bcd5(),
            );
            // Add script to list.
            let mut list = Factory::script_list(Isolate::factory(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>,
            )));
            list = WeakArrayList::AddToEnd(
                Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
                list,
                MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<Script>(script)),
            );
            Heap::SetRootScriptList(
                Isolate::heap(Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>)),
                Tagged_Object::new_TaggedImpl_1_usize(list.internal_op_deref_const_a21ff().base.base),
            );
        }
        Deserializer::<Isolate>::internal_PostProcessExposedTrustedObjects_ab96b(this as *mut Deserializer<Isolate>);
    }
}

impl OffThreadObjectDeserializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut LocalIsolate, data: *const SerializedCodeData) {
        Deserializer::<LocalIsolate>::ctor_LocalIsolate_ptr(
            this as *mut Deserializer<LocalIsolate>,
            isolate,
            SerializedCodeData::UntrustedPayload(data),
            SerializedCodeData::TrustedPayload(data),
            SerializedData::GetMagicNumber(data as *const SerializedData),
            /* deserializing_user_code */ true,
            /* can_rehash */ false,
            deserializer_snapshot_trust_level::kUntrustedWithTrustedSection,
        );
        *(this as *mut *const rt::Table) = &raw const OffThreadObjectDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn DeserializeSharedFunctionInfo(
        isolate: *mut LocalIsolate,
        data: *const SerializedCodeData,
        deserialized_scripts: *mut vector_Handle_Script,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        rt::local!(d, Self);
        Self::ctor(d, isolate, data);
        let _d = rt::guard(d);
        // Attach the empty string as the source.
        Deserializer::<LocalIsolate>::AddAttachedObject(
            d as *mut Deserializer<LocalIsolate>,
            DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_empty_string_685d9(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                ),
            ),
        );
        let mut result = DirectHandle::<HeapObject>::new();
        if !Self::Deserialize(d, deserialized_scripts).internal_ToHandle_T_const_282_87837(&raw mut result) {
            return MaybeDirectHandle::<SharedFunctionInfo>::new();
        }
        MaybeDirectHandle::<SharedFunctionInfo>::new_T_259::<SharedFunctionInfo>(
            internal_Cast_T_SourceLocation_520_cef79::<HeapObject, SharedFunctionInfo>(
                result,
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    /// Deserialize an object graph. Fail gracefully.
    pub unsafe fn Deserialize(
        this: *mut Self,
        deserialized_scripts: *mut vector_Handle_Script,
    ) -> MaybeDirectHandle<HeapObject> {
        rt::local!(scope, LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(
            scope,
            Deserializer::<LocalIsolate>::isolate(this as *const Deserializer<LocalIsolate>),
        );
        let _scope = rt::guard(scope);
        let result = Deserializer::<LocalIsolate>::internal_DeserializeUntrustedSection_03eda(
            this as *mut Deserializer<LocalIsolate>,
        );
        Deserializer::<LocalIsolate>::internal_DeserializeTrustedSection_08de0(this as *mut Deserializer<LocalIsolate>);
        rt::check!(
            Deserializer::<LocalIsolate>::new_instruction_stream_objects(this as *const Deserializer<LocalIsolate>)
                .empty(),
            V8_Fatal,
            c"new_instruction_stream_objects().empty()"
        );
        rt::check!(
            Deserializer::<LocalIsolate>::new_maps(this as *const Deserializer<LocalIsolate>).empty(),
            V8_Fatal,
            c"new_maps().empty()"
        );
        Deserializer::<LocalIsolate>::internal_Rehash_10aa1(this as *mut Deserializer<LocalIsolate>);
        Self::CommitPostProcessedObjects(this, deserialized_scripts);
        MaybeDirectHandle::<HeapObject>::new_T_259::<HeapObject>(
            LocalHandleScope::CloseAndEscape_HeapObject_DirectHandle(scope, result),
        )
    }

    pub unsafe fn CommitPostProcessedObjects(this: *mut Self, deserialized_scripts: *mut vector_Handle_Script) {
        // TODO(leszeks): Figure out a better way of dealing with scripts.
        let _cmp = CmpEQImpl_usize_i32(
            Deserializer::<LocalIsolate>::new_scripts(this as *const Deserializer<LocalIsolate>).size(),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"new_scripts().size() == 1");
        let range_1 = Deserializer::<LocalIsolate>::new_scripts(this as *const Deserializer<LocalIsolate>);
        for script in rt::values(range_1.begin(), range_1.end()) {
            // Assign a new script id to avoid collision.
            Script::set_id(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                LocalIsolate::GetNextScriptId(Deserializer::<LocalIsolate>::isolate(
                    this as *const Deserializer<LocalIsolate>,
                )),
            );
            Deserializer::<LocalIsolate>::internal_LogScriptEvents_Tagged_Script_a0b3a(
                this as *mut Deserializer<LocalIsolate>,
                script.internal_op_deref_const_6bcd5(),
            );
            vector_Handle_Script::__Cr_push_back_T_780bf(
                deserialized_scripts,
                LocalHeap::internal_NewPersistentHandle_T_99_9018f::<Script>(
                    LocalIsolate::heap(Deserializer::<LocalIsolate>::isolate(
                        this as *const Deserializer<LocalIsolate>,
                    )),
                    script,
                ),
            );
        }
        Deserializer::<LocalIsolate>::internal_PostProcessExposedTrustedObjects_cee62(
            this as *mut Deserializer<LocalIsolate>,
        );
    }
}

/// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectDeserializer {
    pub base: Deserializer<Isolate>,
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
                Deserializer::<Isolate>::internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2479d(
                    p0 as *mut Deserializer<Isolate>,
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
                Deserializer::<Isolate>::internal_Synchronize_SyncTag_70fcf(p0 as *mut Deserializer<Isolate>, p1)
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl ObjectDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Deserializer::<Isolate>::internal_dtor_3c613(this as *mut Deserializer<Isolate>);
    }
}

/// Deserializes the object graph rooted at a given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadObjectDeserializer {
    pub base: Deserializer<LocalIsolate>,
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
                Deserializer::<LocalIsolate>::internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_06c2c(
                    p0 as *mut Deserializer<LocalIsolate>,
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
                Deserializer::<LocalIsolate>::internal_Synchronize_SyncTag_e8938(
                    p0 as *mut Deserializer<LocalIsolate>,
                    p1,
                )
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl OffThreadObjectDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Deserializer::<LocalIsolate>::internal_dtor_f57b6(this as *mut Deserializer<LocalIsolate>);
    }
}
