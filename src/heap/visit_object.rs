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
use crate::src::heap::heap_visitor::{HeapVisitor, ShouldVisitFullJsObject};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, ProtectedMaybeObjectSlot,
    ProtectedPointerSlot,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::visitors::ObjectVisitor;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorForwarder {
    pub base: HeapVisitor<ObjectVisitorForwarder>,
    pub visitor: Ptr<ObjectVisitor>,
}

rt::derives!(ObjectVisitorForwarder, base: HeapVisitor<ObjectVisitorForwarder>);

impl ObjectVisitorForwarder {
    #[inline]
    pub unsafe fn destroy(&self) { HeapVisitor::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, visitor: Ptr<ObjectVisitor>) -> Self {
        let mut this = Self { base: HeapVisitor::<Self>::from_isolate_object_visitor_forwarder(isolate), visitor };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_VISITOR_FORWARDER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_local_isolate(isolate: Ptr<LocalIsolate>, visitor: Ptr<ObjectVisitor>) -> Self {
        let mut this = Self { base: HeapVisitor::<Self>::new(isolate), visitor };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(OBJECT_VISITOR_FORWARDER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn should_visit_full_js_object() -> bool { true }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visitor.visit_pointers(host, start, end);
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        self.visitor.visit_pointers_compressed_maybe_object_slot(host, start, end);
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        self.visitor.visit_instruction_stream_pointer(host, slot);
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visitor.dyn_visit_custom_weak_pointers(host, start, end);
    }

    #[inline]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, slot: CompressedObjectSlot) {
        self.visitor.visit_pointers(host, slot, slot.add(1));
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
    ) {
        self.visitor.visit_pointers_compressed_maybe_object_slot(host, slot, slot.add(1));
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointer(&self, host: TaggedHeapObject, slot: CompressedObjectSlot) {
        self.visitor.dyn_visit_custom_weak_pointer(host, slot);
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        self.visitor.dyn_visit_code_target(host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        self.visitor.dyn_visit_embedded_pointer(host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_external_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        self.visitor.dyn_visit_external_reference(host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_internal_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        self.visitor.dyn_visit_internal_reference(host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_off_heap_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        self.visitor.dyn_visit_off_heap_target(host, rinfo);
    }

    #[inline]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        self.visitor.dyn_visit_external_pointer(host, slot);
    }

    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(&self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        self.visitor.dyn_visit_cpp_heap_pointer(host, slot);
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        &self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        self.visitor.dyn_visit_ephemeron(host, index, key, value);
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        self.visitor.dyn_visit_trusted_pointer(host, slot, mode);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(&self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        self.visitor.dyn_visit_protected_pointer(host, slot);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        &self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        self.visitor.dyn_visit_protected_pointer_protected_maybe_object_slot(host, slot);
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        self.visitor.dyn_visit_trusted_pointer_table_entry(host, slot);
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(&self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        self.visitor.dyn_visit_js_dispatch_table_entry(host, handle);
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) { unreachable!() }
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointer: |p0, p1, p2| unsafe { (*p0).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2)) },
            visit_pointer_2: |p0, p1, p2| unsafe {
                (*p0).visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_ephemeron(rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                (*p0).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                (*p0).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                (*p0).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                (*p0).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                (*p0).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

rt::forward!(ObjectVisitorForwarder as ShouldVisitFullJsObject: should_visit_full_js_object() -> bool = Self::should_visit_full_js_object);

pub unsafe fn visit_object(isolate: Ptr<Isolate>, object: TaggedHeapObject, visitor: Ptr<ObjectVisitor>) {
    visitor.dyn_visit_map_pointer(object);
    let forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    forward_visitor.visit(object);
}

pub unsafe fn visit_object_local_isolate(
    isolate: Ptr<LocalIsolate>,
    object: TaggedHeapObject,
    visitor: Ptr<ObjectVisitor>,
) {
    visitor.dyn_visit_map_pointer(object);
    let forward_visitor = ObjectVisitorForwarder::new_local_isolate(isolate, visitor);
    forward_visitor.visit(object);
}

pub unsafe fn visit_object_body(isolate: Ptr<Isolate>, object: TaggedHeapObject, visitor: Ptr<ObjectVisitor>) {
    let forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    forward_visitor.visit(object);
}

pub unsafe fn visit_object_body_map(
    isolate: Ptr<Isolate>,
    map: Tagged<Map>,
    object: TaggedHeapObject,
    visitor: Ptr<ObjectVisitor>,
) {
    let forward_visitor = ObjectVisitorForwarder::new(isolate, visitor);
    forward_visitor.visit_map_object_visitor_forwarder(map, object);
}

pub unsafe fn visit_object_body_local_isolate(
    isolate: Ptr<LocalIsolate>,
    object: TaggedHeapObject,
    visitor: Ptr<ObjectVisitor>,
) {
    let forward_visitor = ObjectVisitorForwarder::new_local_isolate(isolate, visitor);
    forward_visitor.visit(object);
}
