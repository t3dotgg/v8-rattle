// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/visit-object.cc

use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::TrustedPointerMode;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::heap::{VisitCppHeapPointer, VisitExternalPointer};
use crate::src::heap::heap_visitor::{HeapVisitorVtable, ShouldVisitFullJsObject, VisitMapPointer};
use crate::src::heap::mark_compact::{
    VisitInstructionStreamPointer, VisitPointer, VisitPointer_2, VisitPointers, VisitPointers_2, VisitProtectedPointer,
    VisitProtectedPointer_2,
};
use crate::src::heap::scavenger::VisitEphemeron;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedMaybeObjectSlot, OffHeapCompressedObjectSlot,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorForwarder {
    pub base: HeapVisitorVtable<ObjectVisitorForwarder>,
    pub visitor: *mut ObjectVisitor,
}

impl ObjectVisitorForwarder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapVisitorVtable::<Self>::destroy(this as *mut HeapVisitorVtable<Self>); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, visitor: *mut ObjectVisitor) -> Self {
        let mut this = Self { base: HeapVisitorVtable::<Self>::from_isolate(isolate), visitor };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const OBJECT_VISITOR_FORWARDER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_local_isolate(isolate: *mut LocalIsolate, visitor: *mut ObjectVisitor) -> Self {
        let mut this = Self { base: HeapVisitorVtable::<Self>::new(isolate), visitor };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const OBJECT_VISITOR_FORWARDER_VTABLE.0.0.slots as *const rt::Table;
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
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_pointers)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_pointers_2)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(
        this: *mut Self,
        host: Tagged<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_instruction_stream_pointer)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_custom_weak_pointers)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_pointers)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(slot),
            rt::same_bytes(slot.base.add(1)),
        );
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_pointers_2)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(slot),
            rt::same_bytes(slot.base.add(1)),
        );
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_custom_weak_pointer)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_code_target)(
            (*this).visitor,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_embedded_pointer)(
            (*this).visitor,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn visit_external_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_external_reference)(
            (*this).visitor,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn visit_internal_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_internal_reference)(
            (*this).visitor,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn visit_off_heap_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_off_heap_target)(
            (*this).visitor,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_external_pointer)(
            (*this).visitor,
            rt::same_bytes(host),
            slot,
        );
    }

    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_cpp_heap_pointer)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_ephemeron)(
            (*this).visitor,
            rt::same_bytes(host),
            index,
            rt::same_bytes(key),
            rt::same_bytes(value),
        );
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_trusted_pointer)(
            (*this).visitor,
            rt::same_bytes(host),
            slot,
            mode as i32,
        );
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_protected_pointer)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedMaybeObjectSlot,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_protected_pointer_2)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        );
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_trusted_pointer_table_entry)(
            (*this).visitor,
            rt::same_bytes(host),
            slot,
        );
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(
        this: *mut Self,
        host: TaggedHeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        ((**((*this).visitor as *const *const ObjectVisitorVtable)).visit_js_dispatch_table_entry)(
            (*this).visitor,
            rt::same_bytes(host),
            rt::same_bytes(handle),
        );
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
        type_info: std::ptr::null(),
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
                    TrustedPointerMode::trusted_pointer_mode(p3),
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

impl ShouldVisitFullJsObject for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn should_visit_full_js_object() -> bool { ObjectVisitorForwarder::should_visit_full_js_object() }
}

impl VisitPointers for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ObjectVisitorForwarder::visit_pointers(this, host, start, end)
    }
}

impl VisitPointers_2 for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        ObjectVisitorForwarder::visit_pointers_compressed_maybe_object_slot(this, host, start, end)
    }
}

impl VisitInstructionStreamPointer for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_instruction_stream_pointer(
        this: *mut Self,
        host: Tagged<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        ObjectVisitorForwarder::visit_instruction_stream_pointer(this, host, slot)
    }
}

impl VisitPointer for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) {
        ObjectVisitorForwarder::visit_pointer(this, host, slot)
    }
}

impl VisitPointer_2 for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, slot: CompressedMaybeObjectSlot) {
        ObjectVisitorForwarder::visit_pointer_compressed_maybe_object_slot(this, host, slot)
    }
}

impl VisitExternalPointer for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ObjectVisitorForwarder::visit_external_pointer(this, host, slot)
    }
}

impl VisitCppHeapPointer for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        ObjectVisitorForwarder::visit_cpp_heap_pointer(this, host, slot)
    }
}

impl VisitEphemeron for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ObjectVisitorForwarder::visit_ephemeron(this, host, index, key, value)
    }
}

impl VisitProtectedPointer_2 for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_protected_pointer(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        ObjectVisitorForwarder::visit_protected_pointer(this, host, slot)
    }
}

impl VisitProtectedPointer for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_protected_pointer(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedMaybeObjectSlot,
    ) {
        ObjectVisitorForwarder::visit_protected_pointer_protected_maybe_object_slot(this, host, slot)
    }
}

impl VisitMapPointer for ObjectVisitorForwarder {
    #[inline(always)]
    unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        ObjectVisitorForwarder::visit_map_pointer(this, host)
    }
}

pub unsafe fn visit_object(isolate: *mut Isolate, object: TaggedHeapObject, visitor: *mut ObjectVisitor) {
    ((**(visitor as *const *const ObjectVisitorVtable)).visit_map_pointer)(visitor, rt::same_bytes(object));
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitorVtable::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}

pub unsafe fn visit_object_local_isolate(
    isolate: *mut LocalIsolate,
    object: TaggedHeapObject,
    visitor: *mut ObjectVisitor,
) {
    ((**(visitor as *const *const ObjectVisitorVtable)).visit_map_pointer)(visitor, rt::same_bytes(object));
    let mut forward_visitor = ObjectVisitorForwarder::new_local_isolate(isolate, visitor);
    HeapVisitorVtable::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}

pub unsafe fn visit_object_body(isolate: *mut Isolate, object: TaggedHeapObject, visitor: *mut ObjectVisitor) {
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitorVtable::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}

pub unsafe fn visit_object_body_map(
    isolate: *mut Isolate,
    map: Tagged<Map>,
    object: TaggedHeapObject,
    visitor: *mut ObjectVisitor,
) {
    let mut forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    HeapVisitorVtable::<ObjectVisitorForwarder>::visit_map_(&raw mut forward_visitor.base, map, object);
}

pub unsafe fn visit_object_body_local_isolate(
    isolate: *mut LocalIsolate,
    object: TaggedHeapObject,
    visitor: *mut ObjectVisitor,
) {
    let mut forward_visitor = ObjectVisitorForwarder::new_local_isolate(isolate, visitor);
    HeapVisitorVtable::<ObjectVisitorForwarder>::visit(&raw mut forward_visitor.base, object);
}
