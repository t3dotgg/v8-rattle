// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/visitors-inl.h, src/objects/visitors.cc, src/objects/visitors.h

use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::common::globals::{GarbageCollector, PtrComprCageBase, TrustedPointerMode};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::marking_visitor::{
    VisitCppHeapPointer, VisitExternalPointer, VisitJsDispatchTableEntry, VisitPointer, VisitPointer_2,
    VisitProtectedPointer, VisitProtectedPointer_2, VisitTrustedPointer, VisitTrustedPointerTableEntry,
};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedMaybeObjectSlot, OffHeapCompressedObjectSlot,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SlotBaseCompressedObjectSlot, SlotBaseFullObjectSlot,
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
    pub const fn sync_tag(number: u32) -> Self {
        if !matches!(number, 0..=27) {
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
    pub const fn root(number: i32) -> Self {
        if !matches!(number, 0..=27) {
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
    pub unsafe fn new() -> Self { Self { vptr: &raw const ROOT_VISITOR_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        ((**(this as *const *const RootVisitorVtable)).visit_root_pointers)(
            this,
            root as i32,
            description,
            rt::same_bytes(p),
            rt::same_bytes(p.base.add_u32(1)),
        );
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
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        unreachable!()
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
        ((**(this as *const *const RootVisitorVtable)).visit_root_pointer)(
            this,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(istream_or_smi_zero_slot),
        );
        ((**(this as *const *const RootVisitorVtable)).visit_root_pointer)(
            this,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(code_slot),
        );
    }

    /// Intended for serialization/deserialization checking: insert, or
    /// check for the presence of, a tag at this position in the stream.
    /// Also used for marking up GC roots in heap snapshots.
    #[inline]
    pub unsafe fn synchronize(this: *mut Self, tag: SyncTag) {}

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
    type_info: std::ptr::null(),
    slots: RootVisitorVtable {
        destroy: RootVisitor::destroy,
        delete: |p0| unsafe {
            RootVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root_pointer(p0, Root::root(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(p0, Root::root(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0, SyncTag::sync_tag(p1)) },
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
    pub unsafe fn new() -> Self { Self { vptr: &raw const OBJECT_VISITOR_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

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
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(p),
            rt::same_bytes(p.base.add(1)),
        );
    }

    #[inline]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointers_2)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(p),
            rt::same_bytes(p.base.add(1)),
        );
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_custom_weak_pointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(p),
            rt::same_bytes(p.base.add(1)),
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
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(key),
        );
        ((**(this as *const *const ObjectVisitorVtable)).visit_pointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(value),
        );
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_external_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_internal_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    /// TODO(ishell): rename to VisitBuiltinEntry.
    #[inline]
    pub unsafe fn visit_off_heap_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {}

    /// Same as `VisitExternalPointer` with the difference that the slot's contents
    /// are known to be managed by `CppHeap`.
    #[inline]
    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {}

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedMaybeObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(
        this: *mut Self,
        host: TaggedHeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry_instruction_stream(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        ((**(this as *const *const ObjectVisitorVtable)).visit_js_dispatch_table_entry)(
            this,
            rt::same_bytes(cast::<Tagged<InstructionStream>, TaggedHeapObject, HeapObject, InstructionStream>(host)),
            rt::same_bytes(handle),
        );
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
    type_info: std::ptr::null(),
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
            ObjectVisitor::visit_trusted_pointer(
                p0,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::trusted_pointer_mode(p3),
            )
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

impl VisitPointer for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        ObjectVisitor::visit_pointer(this, host, p)
    }
}

impl VisitPointer_2 for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) {
        ObjectVisitor::visit_pointer_compressed_maybe_object_slot(this, host, p)
    }
}

impl VisitExternalPointer for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ObjectVisitor::visit_external_pointer(this, host, slot)
    }
}

impl VisitCppHeapPointer for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        ObjectVisitor::visit_cpp_heap_pointer(this, host, slot)
    }
}

impl VisitTrustedPointer for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        ObjectVisitor::visit_trusted_pointer(this, host, slot, mode)
    }
}

impl VisitProtectedPointer for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_protected_pointer(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        ObjectVisitor::visit_protected_pointer(this, host, slot)
    }
}

impl VisitProtectedPointer_2 for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_protected_pointer(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedMaybeObjectSlot,
    ) {
        ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(this, host, slot)
    }
}

impl VisitTrustedPointerTableEntry for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        ObjectVisitor::visit_trusted_pointer_table_entry(this, host, slot)
    }
}

impl VisitJsDispatchTableEntry for ObjectVisitor {
    #[inline(always)]
    unsafe fn visit_js_dispatch_table_entry(
        this: *mut Self,
        host: TaggedHeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        ObjectVisitor::visit_js_dispatch_table_entry(this, host, handle)
    }
}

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
        type_info: std::ptr::null(),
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
                    TrustedPointerMode::trusted_pointer_mode(p3),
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
        this.base.vptr = &raw const CLIENT_ROOT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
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
                ((**((*this).actual_visitor as *const *const RootVisitorVtable)).visit_root_pointer)(
                    (*this).actual_visitor,
                    root as i32,
                    description,
                    rt::same_bytes(p),
                );
            }
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        ((**((*this).actual_visitor as *const *const RootVisitorVtable)).visit_compressed_root_pointers)(
            (*this).actual_visitor,
            root as i32,
            description,
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn synchronize(this: *mut Self, tag: SyncTag) {
        ((**((*this).actual_visitor as *const *const RootVisitorVtable)).synchronize)(
            (*this).actual_visitor,
            tag as u32,
        );
    }

    #[inline]
    pub unsafe fn visit_running_code(this: *mut Self, code_slot: FullObjectSlot, maybe_istream_slot: FullObjectSlot) {}

    #[inline(always)]
    pub unsafe fn is_shared_heap_object(object: TaggedObject) -> bool {
        is_heap_object(object)
            && HeapLayout::in_writable_shared_space(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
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
        type_info: std::ptr::null(),
        slots: ClientRootVisitorVtable {
            destroy: ClientRootVisitor::destroy,
            delete: |p0| unsafe {
                ClientRootVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                ClientRootVisitor::visit_root_pointers(p0, Root::root(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                ClientRootVisitor::visit_compressed_root_pointers(
                    p0,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                ClientRootVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { ClientRootVisitor::synchronize(p0, SyncTag::sync_tag(p1)) },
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
        this.base.base.vptr = &raw const CLIENT_OBJECT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        if !Self::is_shared_heap_object(
            p.load_with_cage_base(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases)),
        ) {
            return;
        }
        ((**((*this).actual_visitor as *const *const ObjectVisitorVtable)).visit_pointer)(
            (*this).actual_visitor as *mut ObjectVisitor,
            rt::same_bytes(host),
            rt::same_bytes(p),
        );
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
            Self::visit_pointer(this, host, p);
            SlotBaseCompressedObjectSlot::inc(&raw mut p.base);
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
        ((**((*this).actual_visitor as *const *const ObjectVisitorVtable)).visit_map_pointer)(
            (*this).actual_visitor as *mut ObjectVisitor,
            rt::same_bytes(host),
        );
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(
        this: *mut Self,
        host: Tagged<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        if !Self::is_shared_heap_object(TaggedObject::from_tagged_impl(RelocInfo::target_object(rinfo).base)) {
            return;
        }
        ((**((*this).actual_visitor as *const *const ObjectVisitorVtable)).visit_embedded_pointer)(
            (*this).actual_visitor as *mut ObjectVisitor,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline(always)]
    pub unsafe fn is_shared_heap_object(object: TaggedObject) -> bool {
        is_heap_object(object)
            && HeapLayout::in_writable_shared_space(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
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
        type_info: std::ptr::null(),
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
                    TrustedPointerMode::trusted_pointer_mode(p3),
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
        this.base.vptr = &raw const OBJECT_VISITOR_WITH_CAGE_BASES_VTABLE.0.0.slots as *const rt::Table;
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
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
            RelocInfo::visit(
                RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>),
                host,
                this,
            );
            RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
        }
    }
}
