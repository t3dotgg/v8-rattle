// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/visit-object.cc

use std::ptr;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::TrustedPointerMode;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::heap_visitor::{HeapVisitor, ShouldVisitFullJsObject, VisitMapPointer};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, ProtectedMaybeObjectSlot,
    ProtectedPointerSlot,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::objects_body_descriptors::{
    VisitCppHeapPointer_2, VisitEphemeron, VisitExternalPointer_2, VisitPointer, VisitPointerCompressedMaybeObjectSlot,
    VisitPointers, VisitPointersCompressedMaybeObjectSlot, VisitProtectedPointerProtectedMaybeObjectSlot_2,
    VisitProtectedPointer_2,
};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::visitors::ObjectVisitor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorForwarder {
    pub base: HeapVisitor<ObjectVisitorForwarder>,
    pub visitor: *mut ObjectVisitor,
}

impl ObjectVisitorForwarder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapVisitor::<Self>::destroy_object_visitor_forwarder(this as *mut HeapVisitor<Self>);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, visitor: *mut ObjectVisitor) -> Self {
        let mut this = Self { base: HeapVisitor::<Self>::from_isolate_object_visitor_forwarder(isolate), visitor };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(OBJECT_VISITOR_FORWARDER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_local_isolate(isolate: *mut LocalIsolate, visitor: *mut ObjectVisitor) -> Self {
        let mut this = Self { base: HeapVisitor::<Self>::new(isolate), visitor };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(OBJECT_VISITOR_FORWARDER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn should_visit_full_js_object() -> bool { true }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ObjectVisitor::visit_pointers((*this).visitor, host, start, end);
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        ObjectVisitor::visit_pointers_compressed_maybe_object_slot((*this).visitor, host, start, end);
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        ObjectVisitor::visit_instruction_stream_pointer((*this).visitor, host, slot);
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ObjectVisitor::dyn_visit_custom_weak_pointers((*this).visitor, host, start, end);
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) {
        ObjectVisitor::visit_pointers((*this).visitor, host, slot, slot.base.add::<{ SLOT_DATA_SIZE_U32 }>(1));
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
    ) {
        ObjectVisitor::visit_pointers_compressed_maybe_object_slot(
            (*this).visitor,
            host,
            slot,
            slot.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
        );
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) {
        ObjectVisitor::dyn_visit_custom_weak_pointer((*this).visitor, host, slot);
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ObjectVisitor::dyn_visit_code_target((*this).visitor, host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ObjectVisitor::dyn_visit_embedded_pointer((*this).visitor, host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_external_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ObjectVisitor::dyn_visit_external_reference((*this).visitor, host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_internal_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ObjectVisitor::dyn_visit_internal_reference((*this).visitor, host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_off_heap_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ObjectVisitor::dyn_visit_off_heap_target((*this).visitor, host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ObjectVisitor::dyn_visit_external_pointer((*this).visitor, host, slot);
    }

    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        ObjectVisitor::dyn_visit_cpp_heap_pointer((*this).visitor, host, slot);
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ObjectVisitor::dyn_visit_ephemeron((*this).visitor, host, index, key, value);
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        ObjectVisitor::dyn_visit_trusted_pointer((*this).visitor, host, slot, mode);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        ObjectVisitor::dyn_visit_protected_pointer((*this).visitor, host, slot);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        ObjectVisitor::dyn_visit_protected_pointer_protected_maybe_object_slot((*this).visitor, host, slot);
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        ObjectVisitor::dyn_visit_trusted_pointer_table_entry((*this).visitor, host, slot);
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        ObjectVisitor::dyn_visit_js_dispatch_table_entry((*this).visitor, host, handle);
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorForwarderVtable {
    pub destroy: unsafe fn(*mut ObjectVisitorForwarder),
    pub delete: unsafe fn(*mut ObjectVisitorForwarder),
    pub visit_pointers: unsafe fn(*mut ObjectVisitorForwarder, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ObjectVisitorForwarder, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ObjectVisitorForwarder, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ObjectVisitorForwarder, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ObjectVisitorForwarder, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ObjectVisitorForwarder, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ObjectVisitorForwarder, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ObjectVisitorForwarder, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ObjectVisitorForwarder, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ObjectVisitorForwarder, usize),
}

pub static OBJECT_VISITOR_FORWARDER_VTABLE: rt::Const<(rt::VTable<ObjectVisitorForwarderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectVisitorForwarderVtable {
            destroy: ObjectVisitorForwarder::destroy,
            delete: |p0| unsafe {
                ObjectVisitorForwarder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::visit_custom_weak_pointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_pointer_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_custom_weak_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitorForwarder::visit_ephemeron(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_external_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_internal_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_off_heap_target(p0, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_external_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_cpp_heap_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitorForwarder::visit_trusted_pointer(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_protected_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_protected_pointer_protected_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_trusted_pointer_table_entry(p0, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitorForwarder::visit_js_dispatch_table_entry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe { ObjectVisitorForwarder::visit_map_pointer(p0, rt::same_bytes(p1)) },
        },
    },));

rt::forward!(ObjectVisitorForwarder as ShouldVisitFullJsObject: should_visit_full_js_object() -> bool = Self::should_visit_full_js_object);
rt::forward!(ObjectVisitorForwarder as VisitPointers: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot) = Self::visit_pointers);
rt::forward!(ObjectVisitorForwarder as VisitPointersCompressedMaybeObjectSlot: visit_pointers(this: *mut Self, host: TaggedHeapObject, start: CompressedMaybeObjectSlot, end: CompressedMaybeObjectSlot) = Self::visit_pointers_compressed_maybe_object_slot);
rt::forward!(ObjectVisitorForwarder as VisitPointer: visit_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) = Self::visit_pointer);
rt::forward!(ObjectVisitorForwarder as VisitPointerCompressedMaybeObjectSlot: visit_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedMaybeObjectSlot) = Self::visit_pointer_compressed_maybe_object_slot);
rt::forward!(ObjectVisitorForwarder as VisitExternalPointer_2: visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) = Self::visit_external_pointer);
rt::forward!(ObjectVisitorForwarder as VisitCppHeapPointer_2: visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) = Self::visit_cpp_heap_pointer);
rt::forward!(ObjectVisitorForwarder as VisitEphemeron: visit_ephemeron(this: *mut Self, host: TaggedHeapObject, index: i32, key: CompressedObjectSlot, value: CompressedObjectSlot) = Self::visit_ephemeron);
rt::forward!(ObjectVisitorForwarder as VisitProtectedPointer_2: visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) = Self::visit_protected_pointer);
rt::forward!(ObjectVisitorForwarder as VisitProtectedPointerProtectedMaybeObjectSlot_2: visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedMaybeObjectSlot) = Self::visit_protected_pointer_protected_maybe_object_slot);
rt::forward!(ObjectVisitorForwarder as VisitMapPointer: visit_map_pointer(this: *mut Self, host: TaggedHeapObject) = Self::visit_map_pointer);

pub unsafe fn visit_object(isolate: *mut Isolate, object: TaggedHeapObject, visitor: *mut ObjectVisitor) {
    ObjectVisitor::dyn_visit_map_pointer(visitor, object);
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}

pub unsafe fn visit_object_local_isolate(
    isolate: *mut LocalIsolate,
    object: TaggedHeapObject,
    visitor: *mut ObjectVisitor,
) {
    ObjectVisitor::dyn_visit_map_pointer(visitor, object);
    let mut forward_visitor = ObjectVisitorForwarder::new_local_isolate(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}

pub unsafe fn visit_object_body(isolate: *mut Isolate, object: TaggedHeapObject, visitor: *mut ObjectVisitor) {
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}

pub unsafe fn visit_object_body_map(
    isolate: *mut Isolate,
    map: Tagged<Map>,
    object: TaggedHeapObject,
    visitor: *mut ObjectVisitor,
) {
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::visit_map_object_visitor_forwarder(
        &raw mut forward_visitor.base,
        map,
        object,
    );
}

pub unsafe fn visit_object_body_local_isolate(
    isolate: *mut LocalIsolate,
    object: TaggedHeapObject,
    visitor: *mut ObjectVisitor,
) {
    let mut forward_visitor = ObjectVisitorForwarder::new_local_isolate(isolate, visitor);
    HeapVisitor::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}
