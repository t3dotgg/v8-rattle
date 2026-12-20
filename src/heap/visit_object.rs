// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/visit-object.cc

use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::TrustedPointerMode;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::heap_visitor::HeapVisitor;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot, ProtectedMaybeObjectSlot,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitor_vtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorForwarder {
    pub base: HeapVisitor<ObjectVisitorForwarder>,
    pub visitor_: *mut ObjectVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorForwarder_vtable {
    pub destroy: unsafe fn(*mut ObjectVisitorForwarder),
    pub delete: unsafe fn(*mut ObjectVisitorForwarder),
    pub VisitPointers: unsafe fn(*mut ObjectVisitorForwarder, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ObjectVisitorForwarder, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ObjectVisitorForwarder, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ObjectVisitorForwarder, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ObjectVisitorForwarder, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ObjectVisitorForwarder, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ObjectVisitorForwarder, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ObjectVisitorForwarder, usize),
}

pub static ObjectVisitorForwarder_VTABLE: rt::Const<(rt::VTable<ObjectVisitorForwarder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectVisitorForwarder_vtable {
            destroy: ObjectVisitorForwarder::dtor,
            delete: |p0| unsafe {
                ObjectVisitorForwarder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::VisitPointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::VisitCustomWeakPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitPointer_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitCustomWeakPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitorForwarder::VisitEphemeron(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitExternalReference(p0, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitInternalReference(p0, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitOffHeapTarget(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitProtectedPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::VisitJSDispatchTableEntry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe { ObjectVisitorForwarder::VisitMapPointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl ObjectVisitorForwarder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapVisitor::<Self>::internal_dtor_17bf6(this as *mut HeapVisitor<Self>); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, visitor: *mut ObjectVisitor) -> Self {
        let mut this = Self { base: HeapVisitor::<Self>::internal_new_Isolate_ptr_c3274(isolate), visitor_: visitor };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ObjectVisitorForwarder_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_LocalIsolate_ptr(isolate: *mut LocalIsolate, visitor: *mut ObjectVisitor) -> Self {
        let mut this = Self { base: HeapVisitor::<Self>::new_LocalIsolate_ptr(isolate), visitor_: visitor };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ObjectVisitorForwarder_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ShouldVisitFullJSObject() -> bool { true }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitPointers)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitPointers_2)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitInstructionStreamPointer)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn VisitCustomWeakPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitCustomWeakPointers)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, slot: CompressedObjectSlot) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitPointers)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(slot),
            rt::same_bytes(slot.base.internal_op_add_u32_const_c2153(1)),
        );
    }

    #[inline]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitPointers_2)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(slot),
            rt::same_bytes(slot.base.internal_op_add_u32_const_28566(1)),
        );
    }

    #[inline]
    pub unsafe fn VisitCustomWeakPointer(this: *mut Self, host: Tagged_HeapObject, slot: CompressedObjectSlot) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitCustomWeakPointer)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitCodeTarget)(
            (*this).visitor_,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitEmbeddedPointer)(
            (*this).visitor_,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn VisitExternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitExternalReference)(
            (*this).visitor_,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn VisitInternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitInternalReference)(
            (*this).visitor_,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn VisitOffHeapTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitOffHeapTarget)(
            (*this).visitor_,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitExternalPointer)(
            (*this).visitor_,
            rt::same_bytes(host),
            slot,
        );
    }

    #[inline]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitCppHeapPointer)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        host: Tagged_HeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitEphemeron)(
            (*this).visitor_,
            rt::same_bytes(host),
            index,
            rt::same_bytes(key),
            rt::same_bytes(value),
        );
    }

    #[inline]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitTrustedPointer)(
            (*this).visitor_,
            rt::same_bytes(host),
            slot,
            mode,
        );
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitProtectedPointer)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitProtectedPointer_2)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitTrustedPointerTableEntry)(
            (*this).visitor_,
            rt::same_bytes(host),
            slot,
        );
    }

    #[inline]
    pub unsafe fn VisitJSDispatchTableEntry(
        this: *mut Self,
        host: Tagged_HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        ((**((*this).visitor_ as *const *const ObjectVisitor_vtable)).VisitJSDispatchTableEntry)(
            (*this).visitor_,
            rt::same_bytes(host),
            rt::same_bytes(handle),
        );
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn VisitObject(isolate: *mut Isolate, object: Tagged_HeapObject, visitor: *mut ObjectVisitor) {
    ((**(visitor as *const *const ObjectVisitor_vtable)).VisitMapPointer)(visitor, rt::same_bytes(object));
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::internal_Visit_Tagged_HeapObject_13366(
        &raw mut forward_visitor.base,
        object,
    );
}

pub unsafe fn VisitObject_LocalIsolate_ptr(
    isolate: *mut LocalIsolate,
    object: Tagged_HeapObject,
    visitor: *mut ObjectVisitor,
) {
    ((**(visitor as *const *const ObjectVisitor_vtable)).VisitMapPointer)(visitor, rt::same_bytes(object));
    let mut forward_visitor = ObjectVisitorForwarder::new_LocalIsolate_ptr(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::internal_Visit_Tagged_HeapObject_13366(
        &raw mut forward_visitor.base,
        object,
    );
}

pub unsafe fn VisitObjectBody(isolate: *mut Isolate, object: Tagged_HeapObject, visitor: *mut ObjectVisitor) {
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::internal_Visit_Tagged_HeapObject_13366(
        &raw mut forward_visitor.base,
        object,
    );
}

pub unsafe fn VisitObjectBody_Tagged_Map(
    isolate: *mut Isolate,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    object: Tagged_HeapObject,
    visitor: *mut ObjectVisitor,
) {
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::internal_Visit_Tagged_Map_Tagged_HeapObject_6b631(
        &raw mut forward_visitor.base,
        map,
        object,
    );
}

pub unsafe fn VisitObjectBody_LocalIsolate_ptr(
    isolate: *mut LocalIsolate,
    object: Tagged_HeapObject,
    visitor: *mut ObjectVisitor,
) {
    let mut forward_visitor = ObjectVisitorForwarder::new_LocalIsolate_ptr(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::internal_Visit_Tagged_HeapObject_13366(
        &raw mut forward_visitor.base,
        object,
    );
}
