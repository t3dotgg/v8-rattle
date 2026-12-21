// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/visitors-inl.h, src/objects/visitors.cc, src/objects/visitors.h

use std::ptr;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator};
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
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE,
    TrustedPointerSlot,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::trusted_object::TrustedObject;
use rt::{Place as _, Ptr, Text as _};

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
    pub vptr: Ptr<rt::Table>,
}

impl RootVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ROOT_VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Visits a contiguous arrays of pointers in the half-open range
    /// [start, end). Any or all of the values may be modified on return.
    #[inline(always)]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root_pointers)(
            self.p().raw(),
            root as i32,
            description.raw(),
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root_pointer)(
            self.p().raw(),
            root as i32,
            description.raw(),
            rt::same_bytes(p),
        )
    }

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        self.visit_root_pointers(root, description, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_compressed_root_pointers)(
            self.p().raw(),
            root as i32,
            description.raw(),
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
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_running_code(&self, code_slot: FullObjectSlot, istream_or_smi_zero_slot: FullObjectSlot) {
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_running_code)(
            self.p().raw(),
            rt::same_bytes(code_slot),
            rt::same_bytes(istream_or_smi_zero_slot),
        )
    }

    /// Visits a running Code object and potentially its associated
    /// InstructionStream from the execution stack.
    #[inline]
    pub unsafe fn visit_running_code(&self, code_slot: FullObjectSlot, istream_or_smi_zero_slot: FullObjectSlot) {
        // For most visitors, currently running code is no different than any other
        // on-stack pointer.
        self.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), istream_or_smi_zero_slot);
        self.dyn_visit_root_pointer(Root::StackRoots, Ptr::null(), code_slot);
    }

    #[inline(always)]
    pub unsafe fn dyn_synchronize(&self, tag: SyncTag) {
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).synchronize)(self.p().raw(), tag as u32)
    }

    /// Intended for serialization/deserialization checking: insert, or
    /// check for the presence of, a tag at this position in the stream.
    /// Also used for marking up GC roots in heap snapshots.
    #[inline]
    pub unsafe fn synchronize(&self, tag: SyncTag) {}

    #[inline(always)]
    pub unsafe fn dyn_collector(&self) -> GarbageCollector {
        GarbageCollector::from_raw(((*self.p().cast::<Ptr<RootVisitorVtable>>()).collector)(self.p().raw()))
    }

    /// The type of collector that invokes this visitor. This is used by the
    /// ConservativeStackVisitor to determine which root pointers on the stack
    /// to follow, during conservative stack scanning. For MARK_COMPACTOR (the
    /// default) all pointers are followed, whereas for young generation
    /// collectors only pointers to objects in the young generation are followed.
    #[inline]
    pub unsafe fn collector(&self) -> GarbageCollector { GarbageCollector::MARK_COMPACTOR }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_compressed_root_pointers(
                Root::from_raw(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe { (*p0).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2)) },
        synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { (*p0).collector() as i32 },
    },
},));

/// Abstract base class for visiting, and optionally modifying, the
/// pointers contained in Objects. Used in GC and serialization/deserialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitor {
    pub vptr: Ptr<rt::Table>,
}

impl ObjectVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(OBJECT_VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Visits a contiguous arrays of pointers in the half-open range
    /// [start, end). Any or all of the values may be modified on return.
    #[inline(always)]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_pointers)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_pointers_2)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        )
    }

    /// When V8_EXTERNAL_CODE_SPACE is enabled, visits an InstructionStream pointer
    /// slot. The values may be modified on return. Not used when
    /// V8_EXTERNAL_CODE_SPACE is not enabled (the InstructionStream pointer slots
    /// are visited as a part of on-heap slot visitation - via visit_pointers()).
    #[inline(always)]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_instruction_stream_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_custom_weak_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_custom_weak_pointers)(
            self.p().raw(),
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
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers(host, start, end);
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(p),
        )
    }

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        self.visit_pointers(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_pointer_2)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(p),
        )
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        self.visit_pointers_compressed_maybe_object_slot(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_custom_weak_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_custom_weak_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(p),
        )
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        self.dyn_visit_custom_weak_pointers(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_ephemeron(
        &self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_ephemeron)(
            self.p().raw(),
            rt::same_bytes(host),
            index,
            rt::same_bytes(key),
            rt::same_bytes(value),
        )
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        &self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        self.dyn_visit_pointer(host, key);
        self.dyn_visit_pointer(host, value);
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_code_target)(
            self.p().raw(),
            rt::same_bytes(host),
            rinfo.raw(),
        )
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_embedded_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            rinfo.raw(),
        )
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_external_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_external_reference)(
            self.p().raw(),
            rt::same_bytes(host),
            rinfo.raw(),
        )
    }

    #[inline]
    pub unsafe fn visit_external_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_internal_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_internal_reference)(
            self.p().raw(),
            rt::same_bytes(host),
            rinfo.raw(),
        )
    }

    #[inline]
    pub unsafe fn visit_internal_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_off_heap_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_off_heap_target)(
            self.p().raw(),
            rt::same_bytes(host),
            rinfo.raw(),
        )
    }

    /// TODO(ishell): rename to VisitBuiltinEntry.
    #[inline]
    pub unsafe fn visit_off_heap_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_external_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            slot,
        )
    }

    #[inline]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_cpp_heap_pointer(&self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_cpp_heap_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    /// Same as `VisitExternalPointer` with the difference that the slot's contents
    /// are known to be managed by `CppHeap`.
    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(&self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_trusted_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            slot,
            mode as i32,
        )
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_protected_pointer(&self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_protected_pointer)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(&self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_protected_pointer_protected_maybe_object_slot(
        &self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_protected_pointer_2)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(slot),
        )
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        &self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_trusted_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_trusted_pointer_table_entry)(
            self.p().raw(),
            rt::same_bytes(host),
            slot,
        )
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_js_dispatch_table_entry(&self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_js_dispatch_table_entry)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(handle),
        )
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(&self, host: TaggedHeapObject, handle: JSDispatchHandle) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_js_dispatch_table_entry_instruction_stream(
        &self,
        host: Tagged<InstructionStream>,
        handle: JSDispatchHandle,
    ) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_js_dispatch_table_entry_2)(
            self.p().raw(),
            rt::same_bytes(host),
            rt::same_bytes(handle),
        )
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry_instruction_stream(
        &self,
        host: Tagged<InstructionStream>,
        handle: JSDispatchHandle,
    ) {
        self.dyn_visit_js_dispatch_table_entry(cast::<HeapObject, InstructionStream, _, _>(host), handle);
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_map_pointer(&self, host: TaggedHeapObject) {
        ((*self.p().cast::<Ptr<ObjectVisitorVtable>>()).visit_map_pointer)(self.p().raw(), rt::same_bytes(host))
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) { unreachable!() }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| rt::pure_virtual(),
        visit_pointers_2: |p0, p1, p2, p3| rt::pure_virtual(),
        visit_instruction_stream_pointer: |p0, p1, p2| rt::pure_virtual(),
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
        visit_embedded_pointer: |p0, p1, p2| unsafe { (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2)) },
        visit_external_reference: |p0, p1, p2| unsafe {
            (*p0).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            (*p0).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe { (*p0).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2)) },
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
            (*p0).visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
    },
},));

/// Helper version of ObjectVisitor that also takes care of caching base values
/// of the main pointer compression cage and for the code cage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorWithCageBases {
    pub base: ObjectVisitor,
    pub cage_base: PtrComprCageBase,
    pub code_cage_base: PtrComprCageBase,
}

rt::derives!(ObjectVisitorWithCageBases, base: ObjectVisitor);

impl ObjectVisitorWithCageBases {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitor::destroy(self); }

    /// The pointer compression cage base value used for decompression of all
    /// tagged values except references to InstructionStream objects.
    #[inline]
    pub unsafe fn cage_base(&self) -> PtrComprCageBase { self.cage_base }

    /// The pointer compression cage base value used for decompression of
    /// references to InstructionStream objects.
    #[inline]
    pub unsafe fn code_cage_base(&self) -> PtrComprCageBase { self.code_cage_base }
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| rt::pure_virtual(),
            visit_pointers_2: |p0, p1, p2, p3| rt::pure_virtual(),
            visit_instruction_stream_pointer: |p0, p1, p2| rt::pure_virtual(),
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_map_pointer(rt::same_bytes(p1))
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
    pub actual_visitor: Ptr<RootVisitor>,
}

rt::derives!(ClientRootVisitor, base: RootVisitor);

impl ClientRootVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(actual_visitor: Ptr<RootVisitor>) -> Self {
        let mut this = Self { base: RootVisitor::new(), actual_visitor };
        this.vptr = Ptr::new(rt::table!(CLIENT_ROOT_VISITOR_VTABLE));
        this
    }

    #[inline]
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
                let object = p.deref();
                if !Self::is_shared_heap_object(object) {
                    break 'next;
                }
                self.actual_visitor.dyn_visit_root_pointer(root, description, p);
            }
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        self.actual_visitor.dyn_visit_compressed_root_pointers(root, description, start, end);
    }

    #[inline]
    pub unsafe fn synchronize(&self, tag: SyncTag) { self.actual_visitor.dyn_synchronize(tag); }

    #[inline]
    pub unsafe fn visit_running_code(&self, code_slot: FullObjectSlot, maybe_istream_slot: FullObjectSlot) {}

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
                (*p0).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                (*p0).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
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
    pub actual_visitor: Ptr<ObjectVisitorWithCageBases>,
}

rt::derives!(ClientObjectVisitor, base: ObjectVisitorWithCageBases);

impl ClientObjectVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitorWithCageBases::destroy(self); }

    #[inline]
    pub unsafe fn new(actual_visitor: Ptr<ObjectVisitorWithCageBases>) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::with_cage_base(
                actual_visitor.cage_base(),
                actual_visitor.code_cage_base(),
            ),
            actual_visitor,
        };
        this.vptr = Ptr::new(rt::table!(CLIENT_OBJECT_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        if !Self::is_shared_heap_object(p.load_with_cage_base(self.cage_base())) {
            return;
        }
        self.actual_visitor.dyn_visit_pointer(host, p);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            // The map slot should be handled in visit_map_pointer.
            // DCHECK_NE(host->map_slot(), p);
            // DCHECK(!HasWeakHeapObjectTag(p.load(cage_base())));
            self.visit_pointer(host, p);
            p.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // At the moment, custom roots cannot contain weak pointers.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
        if !Self::is_shared_heap_object(TaggedObject::from_tagged_impl(host.map().base.base)) {
            return;
        }
        self.actual_visitor.dyn_visit_map_pointer(host);
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {}

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        if !Self::is_shared_heap_object(TaggedObject::from_tagged_impl(rinfo.target_object().base)) {
            return;
        }
        self.actual_visitor.dyn_visit_embedded_pointer(host, rinfo);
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe { (*p0).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2)) },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

impl ObjectVisitorWithCageBases {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn with_cage_base(cage_base: PtrComprCageBase, code_cage_base: PtrComprCageBase) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), cage_base, code_cage_base };
        this.vptr = Ptr::new(rt::table!(OBJECT_VISITOR_WITH_CAGE_BASES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        Self::with_cage_base(
            PtrComprCageBase::new(isolate.cage_base()),
            PtrComprCageBase::new(isolate.code_cage_base()),
        )
    }

    #[inline]
    pub unsafe fn from_heap(heap: Ptr<Heap>) -> Self { Self::new(Isolate::from_heap(heap)) }
}

impl RootVisitor {
    pub unsafe fn root_name(root: Root) -> Ptr<i8> {
        match root {
            Root::Bootstrapper => return c"(Bootstrapper)".p(),
            Root::Builtins => return c"(Builtins)".p(),
            Root::ClientHeap => return c"(Client heap)".p(),
            Root::CodeFlusher => return c"(Code flusher)".p(),
            Root::CompilationCache => return c"(Compilation cache)".p(),
            Root::Debug => return c"(Debugger)".p(),
            Root::Extensions => return c"(Extensions)".p(),
            Root::EternalHandles => return c"(Eternal handles)".p(),
            Root::ExternalStringsTable => return c"(External strings)".p(),
            Root::GlobalHandles => return c"(Global handles)".p(),
            Root::HandleScope => return c"(Handle scope)".p(),
            Root::IdentityMap => return c"(Identity map)".p(),
            Root::MicroTasks => return c"(Micro tasks)".p(),
            Root::ReadOnlyRootList => return c"(Read-only roots)".p(),
            Root::Relocatable => return c"(Relocatable)".p(),
            Root::RetainMaps => return c"(Retain maps)".p(),
            Root::SharedHeapObjectCache => return c"(Shareable object cache)".p(),
            Root::SmiRootList => return c"(Smi roots)".p(),
            Root::StackRoots => return c"(Stack roots)".p(),
            Root::StartupObjectCache => return c"(Startup object cache)".p(),
            Root::StringTable => return c"(Internalized strings)".p(),
            Root::StrongRootList => return c"(Strong root list)".p(),
            Root::StrongRoots => return c"(Strong roots)".p(),
            Root::ThreadManager => return c"(Thread manager)".p(),
            Root::TracedHandles => return c"(Traced handles)".p(),
            Root::WeakRoots => return c"(Weak roots)".p(),
            Root::WriteBarrier => return c"(Write barrier)".p(),
            Root::NumberOfRoots => {}
        }
        unreachable!()
    }
}

impl ObjectVisitor {
    /// Visits the relocation info using the given iterator.
    pub unsafe fn visit_reloc_info(&self, host: Tagged<InstructionStream>, it: Ptr<RelocIterator>) {
        // RelocInfo iteration is only valid for fully-initialized InstructionStream
        // objects. Callers must ensure this.
        // DCHECK(host->is_fully_initialized());
        while !it.done() {
            it.rinfo().visit(host, self.p());
            it.next();
        }
    }
}
