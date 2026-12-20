// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/visitors-inl.h, src/objects/visitors.cc, src/objects/visitors.h

use std::ptr;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::common::globals::{GarbageCollector, PtrComprCageBase, TrustedPointerMode};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, OffHeapObjectSlot,
    ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::objects_body_descriptors::{
    VisitCppHeapPointer, VisitExternalPointer, VisitJsDispatchTableEntry, VisitPointerCompressedMaybeObjectSlot_2,
    VisitPointer_2, VisitProtectedPointer, VisitProtectedPointerProtectedMaybeObjectSlot, VisitTrustedPointer,
    VisitTrustedPointerTableEntry,
};
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase,
    TrustedPointerSlot,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::trusted_object::TrustedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorSynchronization {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SyncTag {
    Bootstrapper,
    Builtins,
    ClientHeap,
    CodeFlusher,
    CompilationCache,
    Debug,
    Extensions,
    EternalHandles,
    ExternalStringsTable,
    GlobalHandles,
    HandleScope,
    IdentityMap,
    MicroTasks,
    ReadOnlyRootList,
    Relocatable,
    RetainMaps,
    SharedHeapObjectCache,
    SmiRootList,
    StackRoots,
    StartupObjectCache,
    StringTable,
    StrongRootList,
    StrongRoots,
    ThreadManager,
    TracedHandles,
    WeakRoots,
    WriteBarrier,
    NumberOfSyncTags,
}

impl SyncTag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NumberOfSyncTags as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Root {
    Bootstrapper,
    Builtins,
    ClientHeap,
    CodeFlusher,
    CompilationCache,
    Debug,
    Extensions,
    EternalHandles,
    ExternalStringsTable,
    GlobalHandles,
    HandleScope,
    IdentityMap,
    MicroTasks,
    ReadOnlyRootList,
    Relocatable,
    RetainMaps,
    SharedHeapObjectCache,
    SmiRootList,
    StackRoots,
    StartupObjectCache,
    StringTable,
    StrongRootList,
    StrongRoots,
    ThreadManager,
    TracedHandles,
    WeakRoots,
    WriteBarrier,
    NumberOfRoots,
}

impl Root {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Bootstrapper as i32 || number > Self::NumberOfRoots as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Abstract base class for visiting, and optionally modifying, the
/// pointers contained in roots. Used in GC and serialization/deserialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor {
    pub vptr: *const rt::Table,
}

impl RootVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(ROOT_VISITOR_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Visits a contiguous arrays of pointers in the half-open range
    /// [start, end). Any or all of the values may be modified on return.
    #[inline(always)]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        ((**(this as *const *const RootVisitorVtable)).visit_root_pointers)(
            this,
            root as i32,
            description,
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        ((**(this as *const *const RootVisitorVtable)).visit_root_pointer)(
            this,
            root as i32,
            description,
            rt::same_bytes(p),
        )
    }

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::visit_root_pointers(this, root, description, p, p.base.add::<{ SLOT_DATA_SIZE_USIZE }>(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        ((**(this as *const *const RootVisitorVtable)).visit_compressed_root_pointers)(
            this,
            root as i32,
            description,
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    /// Visits a contiguous arrays of off-heap pointers in the half-open range
    /// [start, end). Any or all of the values may be modified on return.
    ///
    /// On compressed pointer builds, the pointers will be compressed although
    /// they are off-heap.
    ///
    /// This should be implemented for any visitor that visits off-heap data
    /// structures, of which there are currently only two: the string table and the
    /// shared struct type registry. Visitors for those structures are limited in
    /// scope.
    ///
    /// If we ever add new off-heap data structures that we want to walk as roots
    /// using this function, we should make it generic, by
    ///
    ///   1) Making this function pure virtual, and
    ///   2) Implementing it for all visitors.
    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_running_code(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        ((**(this as *const *const RootVisitorVtable)).visit_running_code)(
            this,
            rt::same_bytes(code_slot),
            rt::same_bytes(istream_or_smi_zero_slot),
        )
    }

    /// Visits a running Code object and potentially its associated
    /// InstructionStream from the execution stack.
    #[inline]
    pub unsafe fn visit_running_code(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        // For most visitors, currently running code is no different than any other
        // on-stack pointer.
        Self::dyn_visit_root_pointer(this, Root::StackRoots, ptr::null(), istream_or_smi_zero_slot);
        Self::dyn_visit_root_pointer(this, Root::StackRoots, ptr::null(), code_slot);
    }

    #[inline(always)]
    pub unsafe fn dyn_synchronize(this: *mut Self, tag: SyncTag) {
        ((**(this as *const *const RootVisitorVtable)).synchronize)(this, tag as u32)
    }

    /// Intended for serialization/deserialization checking: insert, or
    /// check for the presence of, a tag at this position in the stream.
    /// Also used for marking up GC roots in heap snapshots.
    #[inline]
    pub unsafe fn synchronize(this: *mut Self, tag: SyncTag) {}

    #[inline(always)]
    pub unsafe fn dyn_collector(this: *const Self) -> GarbageCollector {
        GarbageCollector::from_raw(((**(this as *const *const RootVisitorVtable)).collector)(this))
    }

    /// The type of collector that invokes this visitor. This is used by the
    /// ConservativeStackVisitor to determine which root pointers on the stack
    /// to follow, during conservative stack scanning. For MARK_COMPACTOR (the
    /// default) all pointers are followed, whereas for young generation
    /// collectors only pointers to objects in the young generation are followed.
    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector { GarbageCollector::MARK_COMPACTOR }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorVtable {
    pub destroy: unsafe fn(*mut RootVisitor),
    pub delete: unsafe fn(*mut RootVisitor),
    pub visit_root_pointers: unsafe fn(*mut RootVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut RootVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut RootVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut RootVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut RootVisitor, u32),
    pub collector: unsafe fn(*const RootVisitor) -> i32,
}

pub static ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<RootVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RootVisitorVtable {
        destroy: RootVisitor::destroy,
        delete: |p0| unsafe {
            RootVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0) as i32 },
    },
},));

/// Abstract base class for visiting, and optionally modifying, the
/// pointers contained in Objects. Used in GC and serialization/deserialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitor {
    pub vptr: *const rt::Table,
}

impl ObjectVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(OBJECT_VISITOR_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Visits a contiguous arrays of pointers in the half-open range
    /// [start, end). Any or all of the values may be modified on return.
    #[inline(always)]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointers_2)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    /// When V8_EXTERNAL_CODE_SPACE is enabled, visits an InstructionStream pointer
    /// slot. The values may be modified on return. Not used when
    /// V8_EXTERNAL_CODE_SPACE is not enabled (the InstructionStream pointer slots
    /// are visited as a part of on-heap slot visitation - via VisitPointers()).
    #[inline(always)]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_instruction_stream_pointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_custom_weak_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_custom_weak_pointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    /// Custom weak pointers must be ignored by the GC but not other
    /// visitors. They're used for e.g., lists that are recreated after GC. The
    /// default implementation treats them as strong pointers. Visitors who want to
    /// ignore them must override this function with empty.
    #[inline]
    pub unsafe fn visit_custom_weak_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointer)(this, rt::same_bytes(host), rt::same_bytes(p))
    }

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::visit_pointers(this, host, p, p.base.add::<{ SLOT_DATA_SIZE_U32 }>(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointer_2)(this, rt::same_bytes(host), rt::same_bytes(p))
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::visit_pointers_compressed_maybe_object_slot(this, host, p, p.base.add::<{ SLOT_DATA_SIZE_U32 }>(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_custom_weak_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_custom_weak_pointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(p),
        )
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        Self::dyn_visit_custom_weak_pointers(this, host, p, p.base.add::<{ SLOT_DATA_SIZE_U32 }>(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_ephemeron)(
            this,
            rt::same_bytes(host),
            index,
            rt::same_bytes(key),
            rt::same_bytes(value),
        )
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        Self::dyn_visit_pointer(this, host, key);
        Self::dyn_visit_pointer(this, host, value);
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_code_target)(this, rt::same_bytes(host), rinfo)
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_embedded_pointer)(this, rt::same_bytes(host), rinfo)
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_external_reference(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_external_reference)(this, rt::same_bytes(host), rinfo)
    }

    #[inline]
    pub unsafe fn visit_external_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_internal_reference(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_internal_reference)(this, rt::same_bytes(host), rinfo)
    }

    #[inline]
    pub unsafe fn visit_internal_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_off_heap_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_off_heap_target)(this, rt::same_bytes(host), rinfo)
    }

    /// TODO(ishell): rename to VisitBuiltinEntry.
    #[inline]
    pub unsafe fn visit_off_heap_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_external_pointer)(this, rt::same_bytes(host), slot)
    }

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_cpp_heap_pointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    /// Same as `VisitExternalPointer` with the difference that the slot's contents
    /// are known to be managed by `CppHeap`.
    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_trusted_pointer)(
            this,
            rt::same_bytes(host),
            slot,
            mode as i32,
        )
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_protected_pointer(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedPointerSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_protected_pointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_protected_pointer_2)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_trusted_pointer_table_entry(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_trusted_pointer_table_entry)(
            this,
            rt::same_bytes(host),
            slot,
        )
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_js_dispatch_table_entry)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(handle),
        )
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_js_dispatch_table_entry_instruction_stream(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        handle: JSDispatchHandle,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_js_dispatch_table_entry_2)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(handle),
        )
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry_instruction_stream(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        handle: JSDispatchHandle,
    ) {
        Self::dyn_visit_js_dispatch_table_entry(this, cast::<HeapObject, InstructionStream, _, _>(host), handle);
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_map_pointer)(this, rt::same_bytes(host))
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorVtable {
    pub destroy: unsafe fn(*mut ObjectVisitor),
    pub delete: unsafe fn(*mut ObjectVisitor),
    pub visit_pointers: unsafe fn(*mut ObjectVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ObjectVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ObjectVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ObjectVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ObjectVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ObjectVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ObjectVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ObjectVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ObjectVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ObjectVisitor, usize),
}

pub static OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<ObjectVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectVisitorVtable {
        destroy: ObjectVisitor::destroy,
        delete: |p0| unsafe {
            ObjectVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| rt::pure_virtual(),
        visit_pointers_2: |p0, p1, p2, p3| rt::pure_virtual(),
        visit_instruction_stream_pointer: |p0, p1, p2| rt::pure_virtual(),
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_custom_weak_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointer: |p0, p1, p2| unsafe { ObjectVisitor::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        visit_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_pointer_compressed_maybe_object_slot(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_code_target: |p0, p1, p2| unsafe { ObjectVisitor::visit_code_target(p0, rt::same_bytes(p1), p2) },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe { ObjectVisitor::visit_off_heap_target(p0, rt::same_bytes(p1), p2) },
        visit_external_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_cpp_heap_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_trusted_pointer(p0, rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_trusted_pointer_table_entry(p0, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe { ObjectVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
    },
},));

rt::forward!(ObjectVisitor as VisitPointer_2: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) = Self::visit_pointer);
rt::forward!(ObjectVisitor as VisitPointerCompressedMaybeObjectSlot_2: visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) = Self::visit_pointer_compressed_maybe_object_slot);
rt::forward!(ObjectVisitor as VisitExternalPointer: visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) = Self::visit_external_pointer);
rt::forward!(ObjectVisitor as VisitCppHeapPointer: visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) = Self::visit_cpp_heap_pointer);
rt::forward!(ObjectVisitor as VisitTrustedPointer: visit_trusted_pointer(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot, mode: TrustedPointerMode) = Self::visit_trusted_pointer);
rt::forward!(ObjectVisitor as VisitProtectedPointer: visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) = Self::visit_protected_pointer);
rt::forward!(ObjectVisitor as VisitProtectedPointerProtectedMaybeObjectSlot: visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedMaybeObjectSlot) = Self::visit_protected_pointer_protected_maybe_object_slot);
rt::forward!(ObjectVisitor as VisitTrustedPointerTableEntry: visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) = Self::visit_trusted_pointer_table_entry);
rt::forward!(ObjectVisitor as VisitJsDispatchTableEntry: visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) = Self::visit_js_dispatch_table_entry);

/// Helper version of ObjectVisitor that also takes care of caching base values
/// of the main pointer compression cage and for the code cage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorWithCageBases {
    pub base: ObjectVisitor,
    pub cage_base: PtrComprCageBase,
    pub code_cage_base: PtrComprCageBase,
}

impl ObjectVisitorWithCageBases {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectVisitor::destroy(this as *mut ObjectVisitor); }

    /// The pointer compression cage base value used for decompression of all
    /// tagged values except references to InstructionStream objects.
    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> PtrComprCageBase { (*this).cage_base }

    /// The pointer compression cage base value used for decompression of
    /// references to InstructionStream objects.
    #[inline]
    pub unsafe fn code_cage_base(this: *const Self) -> PtrComprCageBase { (*this).code_cage_base }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorWithCageBasesVtable {
    pub destroy: unsafe fn(*mut ObjectVisitorWithCageBases),
    pub delete: unsafe fn(*mut ObjectVisitorWithCageBases),
    pub visit_pointers: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ObjectVisitorWithCageBases, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ObjectVisitorWithCageBases, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ObjectVisitorWithCageBases, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize),
}

pub static OBJECT_VISITOR_WITH_CAGE_BASES_VTABLE: rt::Const<(rt::VTable<ObjectVisitorWithCageBasesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectVisitorWithCageBasesVtable {
            destroy: ObjectVisitorWithCageBases::destroy,
            delete: |p0| unsafe {
                ObjectVisitorWithCageBases::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| rt::pure_virtual(),
            visit_pointers_2: |p0, p1, p2, p3| rt::pure_virtual(),
            visit_instruction_stream_pointer: |p0, p1, p2| rt::pure_virtual(),
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_custom_weak_pointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::visit_ephemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_code_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_embedded_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                ObjectVisitor::visit_map_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
            },
        },
    },));

/// A wrapper class for root visitors that are used by client isolates during a
/// shared garbage collection. The wrapped visitor only visits heap objects in
/// the shared spaces and ignores everything else.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientRootVisitor {
    pub base: RootVisitor,
    pub actual_visitor: *mut RootVisitor,
}

impl ClientRootVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(actual_visitor: *mut RootVisitor) -> Self {
        let mut this = Self { base: RootVisitor::new(), actual_visitor };
        this.base.vptr = rt::table!(CLIENT_ROOT_VISITOR_VTABLE);
        this
    }

    #[inline]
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
                let object = p.deref();
                if !Self::is_shared_heap_object(object) {
                    break 'next;
                }
                RootVisitor::dyn_visit_root_pointer((*this).actual_visitor, root, description, p);
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        RootVisitor::dyn_visit_compressed_root_pointers((*this).actual_visitor, root, description, start, end);
    }

    #[inline]
    pub unsafe fn synchronize(this: *mut Self, tag: SyncTag) {
        RootVisitor::dyn_synchronize((*this).actual_visitor, tag);
    }

    #[inline]
    pub unsafe fn visit_running_code(this: *mut Self, code_slot: FullObjectSlot, maybe_istream_slot: FullObjectSlot) {}

    #[inline(always)]
    pub unsafe fn is_shared_heap_object(object: TaggedObject) -> bool {
        is_heap_object(object) && HeapLayout::in_writable_shared_space(cast::<HeapObject, Object, _, _>(object))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientRootVisitorVtable {
    pub destroy: unsafe fn(*mut ClientRootVisitor),
    pub delete: unsafe fn(*mut ClientRootVisitor),
    pub visit_root_pointers: unsafe fn(*mut ClientRootVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ClientRootVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ClientRootVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ClientRootVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut ClientRootVisitor, u32),
    pub collector: unsafe fn(*const ClientRootVisitor) -> i32,
}

pub static CLIENT_ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<ClientRootVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ClientRootVisitorVtable {
            destroy: ClientRootVisitor::destroy,
            delete: |p0| unsafe {
                ClientRootVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                ClientRootVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                ClientRootVisitor::visit_compressed_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                ClientRootVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { ClientRootVisitor::synchronize(p0, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

/// A wrapper class for object visitors that are used by client isolates during a
/// shared garbage collection. The wrapped visitor only visits heap objects in
/// the shared spaces and ignores everything else. The type parameter `Visitor`
/// should be a subclass of `ObjectVisitorWithCageBases`, or a similar class that
/// provides the required interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientObjectVisitor {
    pub base: ObjectVisitorWithCageBases,
    pub actual_visitor: *mut ObjectVisitorWithCageBases,
}

impl ClientObjectVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ObjectVisitorWithCageBases::destroy(this as *mut ObjectVisitorWithCageBases);
    }

    #[inline]
    pub unsafe fn new(actual_visitor: *mut ObjectVisitorWithCageBases) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::with_cage_base(
                ObjectVisitorWithCageBases::cage_base(actual_visitor),
                ObjectVisitorWithCageBases::code_cage_base(actual_visitor),
            ),
            actual_visitor,
        };
        this.base.base.vptr = rt::table!(CLIENT_OBJECT_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        if !Self::is_shared_heap_object(
            p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases)),
        ) {
            return;
        }
        ObjectVisitor::dyn_visit_pointer((*this).actual_visitor as *mut ObjectVisitor, host, p);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            // DCHECK_NE(host->map_slot(), p);
            // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
            Self::visit_pointer(this, host, p);
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // At the moment, custom roots cannot contain weak pointers.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        if !Self::is_shared_heap_object(TaggedObject::from_tagged_impl(HeapObject::map(host.arrow()).base.base)) {
            return;
        }
        ObjectVisitor::dyn_visit_map_pointer((*this).actual_visitor as *mut ObjectVisitor, host);
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        if !Self::is_shared_heap_object(TaggedObject::from_tagged_impl(RelocInfo::target_object(rinfo).base)) {
            return;
        }
        ObjectVisitor::dyn_visit_embedded_pointer((*this).actual_visitor as *mut ObjectVisitor, host, rinfo);
    }

    #[inline(always)]
    pub unsafe fn is_shared_heap_object(object: TaggedObject) -> bool {
        is_heap_object(object) && HeapLayout::in_writable_shared_space(cast::<HeapObject, Object, _, _>(object))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientObjectVisitorVtable {
    pub destroy: unsafe fn(*mut ClientObjectVisitor),
    pub delete: unsafe fn(*mut ClientObjectVisitor),
    pub visit_pointers: unsafe fn(*mut ClientObjectVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ClientObjectVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ClientObjectVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ClientObjectVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ClientObjectVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ClientObjectVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ClientObjectVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ClientObjectVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ClientObjectVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ClientObjectVisitor, usize),
}

pub static CLIENT_OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<ClientObjectVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ClientObjectVisitorVtable {
            destroy: ClientObjectVisitor::destroy,
            delete: |p0| unsafe {
                ClientObjectVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                ClientObjectVisitor::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                ClientObjectVisitor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                ClientObjectVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_custom_weak_pointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ClientObjectVisitor::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::visit_ephemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                ClientObjectVisitor::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                ClientObjectVisitor::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe { ClientObjectVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl ObjectVisitorWithCageBases {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn with_cage_base(cage_base: PtrComprCageBase, code_cage_base: PtrComprCageBase) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), cage_base, code_cage_base };
        this.base.vptr = rt::table!(OBJECT_VISITOR_WITH_CAGE_BASES_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self::with_cage_base(
            PtrComprCageBase::new(Isolate::cage_base(isolate)),
            PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
        )
    }

    #[inline]
    pub unsafe fn from_heap(heap: *mut Heap) -> Self { Self::new(Isolate::from_heap(heap)) }
}

impl RootVisitor {
    pub unsafe fn root_name(root: Root) -> *const i8 {
        match root {
            Root::Bootstrapper => return c"(Bootstrapper)".as_ptr(),
            Root::Builtins => return c"(Builtins)".as_ptr(),
            Root::ClientHeap => return c"(Client heap)".as_ptr(),
            Root::CodeFlusher => return c"(Code flusher)".as_ptr(),
            Root::CompilationCache => return c"(Compilation cache)".as_ptr(),
            Root::Debug => return c"(Debugger)".as_ptr(),
            Root::Extensions => return c"(Extensions)".as_ptr(),
            Root::EternalHandles => return c"(Eternal handles)".as_ptr(),
            Root::ExternalStringsTable => return c"(External strings)".as_ptr(),
            Root::GlobalHandles => return c"(Global handles)".as_ptr(),
            Root::HandleScope => return c"(Handle scope)".as_ptr(),
            Root::IdentityMap => return c"(Identity map)".as_ptr(),
            Root::MicroTasks => return c"(Micro tasks)".as_ptr(),
            Root::ReadOnlyRootList => return c"(Read-only roots)".as_ptr(),
            Root::Relocatable => return c"(Relocatable)".as_ptr(),
            Root::RetainMaps => return c"(Retain maps)".as_ptr(),
            Root::SharedHeapObjectCache => return c"(Shareable object cache)".as_ptr(),
            Root::SmiRootList => return c"(Smi roots)".as_ptr(),
            Root::StackRoots => return c"(Stack roots)".as_ptr(),
            Root::StartupObjectCache => return c"(Startup object cache)".as_ptr(),
            Root::StringTable => return c"(Internalized strings)".as_ptr(),
            Root::StrongRootList => return c"(Strong root list)".as_ptr(),
            Root::StrongRoots => return c"(Strong roots)".as_ptr(),
            Root::ThreadManager => return c"(Thread manager)".as_ptr(),
            Root::TracedHandles => return c"(Traced handles)".as_ptr(),
            Root::WeakRoots => return c"(Weak roots)".as_ptr(),
            Root::WriteBarrier => return c"(Write barrier)".as_ptr(),
            Root::NumberOfRoots => {}
        }
        unreachable!()
    }
}

impl ObjectVisitor {
    /// Visits the relocation info using the given iterator.
    pub unsafe fn visit_reloc_info(this: *mut Self, host: Tagged<InstructionStream>, it: *mut RelocIterator) {
        // RelocInfo iteration is only valid for fully-initialized InstructionStream
        // objects. Callers must ensure this.
        // DCHECK(host->is_fully_initialized());
        while !RelocIteratorBase::done(it as *const RelocIteratorBase<RelocInfo>) {
            RelocInfo::visit(RelocIteratorBase::rinfo(it as *mut RelocIteratorBase<RelocInfo>), host, this);
            RelocIteratorBase::next(it as *mut RelocIteratorBase<RelocInfo>);
        }
    }
}
