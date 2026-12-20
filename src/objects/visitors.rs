// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/visitors-inl.h, src/objects/visitors.cc, src/objects/visitors.h

use crate::include::v8_source_location::SourceLocation;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::common::globals::{GarbageCollector, PtrComprCageBase, TrustedPointerMode, garbage_collector};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_00f89};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot, ProtectedMaybeObjectSlot,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SlotBase_CompressedObjectSlot_u32_4,
    SlotBase_FullObjectSlot_usize_8, TrustedPointerSlot, internal_kSlotDataSize_4d82c, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;

impl ObjectVisitorWithCageBases {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new_PtrComprCageBase(cage_base: PtrComprCageBase, code_cage_base: PtrComprCageBase) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), cage_base_: cage_base, code_cage_base_: code_cage_base };
        this.base.vptr = &raw const ObjectVisitorWithCageBases_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_Isolate_ptr(isolate: *mut Isolate) -> Self {
        Self::new_PtrComprCageBase(
            PtrComprCageBase::new(Isolate::cage_base(isolate)),
            PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
        )
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self::new_Isolate_ptr(Isolate::FromHeap(heap)) }
}

impl ClientRootVisitor {
    #[inline]
    pub unsafe fn VisitRunningCode(this: *mut Self, code_slot: FullObjectSlot, maybe_istream_slot: FullObjectSlot) {}

    #[inline(always)]
    pub unsafe fn IsSharedHeapObject(object: Tagged_Object) -> bool {
        IsHeapObject(object)
            && HeapLayout::InWritableSharedSpace(Cast_HeapObject_Object_Tagged(
                object,
                SourceLocation::CurrentIfDebug(),
            ))
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(actual_visitor: *mut RootVisitor) -> Self {
        let mut this = Self { base: RootVisitor::new(), actual_visitor_: actual_visitor };
        this.base.vptr = &raw const ClientRootVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            'next: {
                let object = p.op_deref();
                if !Self::IsSharedHeapObject(object) {
                    break 'next;
                }
                ((**((*this).actual_visitor_ as *const *const RootVisitor_vtable)).VisitRootPointer)(
                    (*this).actual_visitor_,
                    root,
                    description,
                    rt::same_bytes(p),
                );
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        ((**((*this).actual_visitor_ as *const *const RootVisitor_vtable)).VisitCompressedRootPointers)(
            (*this).actual_visitor_,
            root,
            description,
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    #[inline]
    pub unsafe fn Synchronize(this: *mut Self, tag: VisitorSynchronization_SyncTag) {
        ((**((*this).actual_visitor_ as *const *const RootVisitor_vtable)).Synchronize)((*this).actual_visitor_, tag);
    }
}

impl ClientObjectVisitor {
    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        if !Self::IsSharedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(HeapObject::map(host.op_arrow()).base.base))
        {
            return;
        }
        ((**((*this).actual_visitor_ as *const *const ObjectVisitor_vtable)).VisitMapPointer)(
            (*this).actual_visitor_ as *mut ObjectVisitor,
            rt::same_bytes(host),
        );
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        if !Self::IsSharedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(RelocInfo::target_object(rinfo).base)) {
            return;
        }
        ((**((*this).actual_visitor_ as *const *const ObjectVisitor_vtable)).VisitEmbeddedPointer)(
            (*this).actual_visitor_ as *mut ObjectVisitor,
            rt::same_bytes(host),
            rinfo,
        );
    }

    #[inline(always)]
    pub unsafe fn IsSharedHeapObject(object: Tagged_Object) -> bool {
        IsHeapObject(object)
            && HeapLayout::InWritableSharedSpace(Cast_HeapObject_Object_Tagged(
                object,
                SourceLocation::CurrentIfDebug(),
            ))
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectVisitorWithCageBases::dtor(this as *mut ObjectVisitorWithCageBases); }

    #[inline]
    pub unsafe fn new(actual_visitor: *mut ObjectVisitorWithCageBases) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::new_PtrComprCageBase(
                ObjectVisitorWithCageBases::cage_base(actual_visitor),
                ObjectVisitorWithCageBases::code_cage_base(actual_visitor),
            ),
            actual_visitor_: actual_visitor,
        };
        this.base.base.vptr = &raw const ClientObjectVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        if !Self::IsSharedHeapObject(
            p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases)),
        ) {
            return;
        }
        ((**((*this).actual_visitor_ as *const *const ObjectVisitor_vtable)).VisitPointer)(
            (*this).actual_visitor_ as *mut ObjectVisitor,
            rt::same_bytes(host),
            rt::same_bytes(p),
        );
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            Self::VisitPointer(this, host, p);
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // At the moment, custom roots cannot contain weak pointers.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl RootVisitor {
    pub unsafe fn RootName(root: Root) -> *const i8 {
        match root {
            root::kBootstrapper => return c"(Bootstrapper)".as_ptr(),
            root::kBuiltins => return c"(Builtins)".as_ptr(),
            root::kClientHeap => return c"(Client heap)".as_ptr(),
            root::kCodeFlusher => return c"(Code flusher)".as_ptr(),
            root::kCompilationCache => return c"(Compilation cache)".as_ptr(),
            root::kDebug => return c"(Debugger)".as_ptr(),
            root::kExtensions => return c"(Extensions)".as_ptr(),
            root::kEternalHandles => return c"(Eternal handles)".as_ptr(),
            root::kExternalStringsTable => return c"(External strings)".as_ptr(),
            root::kGlobalHandles => return c"(Global handles)".as_ptr(),
            root::kHandleScope => return c"(Handle scope)".as_ptr(),
            root::kIdentityMap => return c"(Identity map)".as_ptr(),
            root::kMicroTasks => return c"(Micro tasks)".as_ptr(),
            root::kReadOnlyRootList => return c"(Read-only roots)".as_ptr(),
            root::kRelocatable => return c"(Relocatable)".as_ptr(),
            root::kRetainMaps => return c"(Retain maps)".as_ptr(),
            root::kSharedHeapObjectCache => return c"(Shareable object cache)".as_ptr(),
            root::kSmiRootList => return c"(Smi roots)".as_ptr(),
            root::kStackRoots => return c"(Stack roots)".as_ptr(),
            root::kStartupObjectCache => return c"(Startup object cache)".as_ptr(),
            root::kStringTable => return c"(Internalized strings)".as_ptr(),
            root::kStrongRootList => return c"(Strong root list)".as_ptr(),
            root::kStrongRoots => return c"(Strong roots)".as_ptr(),
            root::kThreadManager => return c"(Thread manager)".as_ptr(),
            root::kTracedHandles => return c"(Traced handles)".as_ptr(),
            root::kWeakRoots => return c"(Weak roots)".as_ptr(),
            root::kWriteBarrier => return c"(Write barrier)".as_ptr(),
            root::kNumberOfRoots => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl ObjectVisitor {
    /// Visits the relocation info using the given iterator.
    pub unsafe fn VisitRelocInfo(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        it: *mut RelocIterator,
    ) {
        // RelocInfo iteration is only valid for fully-initialized InstructionStream
        // objects. Callers must ensure this.
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
            RelocInfo::Visit_ObjectVisitor(
                RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>),
                host,
                this,
            );
            RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorSynchronization {
    pub _empty: u8,
}

pub type VisitorSynchronization_SyncTag = u32;
impl VisitorSynchronization {
    pub const kBootstrapper: VisitorSynchronization_SyncTag = 0;
    pub const kBuiltins: VisitorSynchronization_SyncTag = 1;
    pub const kClientHeap: VisitorSynchronization_SyncTag = 2;
    pub const kCodeFlusher: VisitorSynchronization_SyncTag = 3;
    pub const kCompilationCache: VisitorSynchronization_SyncTag = 4;
    pub const kDebug: VisitorSynchronization_SyncTag = 5;
    pub const kExtensions: VisitorSynchronization_SyncTag = 6;
    pub const kEternalHandles: VisitorSynchronization_SyncTag = 7;
    pub const kExternalStringsTable: VisitorSynchronization_SyncTag = 8;
    pub const kGlobalHandles: VisitorSynchronization_SyncTag = 9;
    pub const kHandleScope: VisitorSynchronization_SyncTag = 10;
    pub const kIdentityMap: VisitorSynchronization_SyncTag = 11;
    pub const kMicroTasks: VisitorSynchronization_SyncTag = 12;
    pub const kReadOnlyRootList: VisitorSynchronization_SyncTag = 13;
    pub const kRelocatable: VisitorSynchronization_SyncTag = 14;
    pub const kRetainMaps: VisitorSynchronization_SyncTag = 15;
    pub const kSharedHeapObjectCache: VisitorSynchronization_SyncTag = 16;
    pub const kSmiRootList: VisitorSynchronization_SyncTag = 17;
    pub const kStackRoots: VisitorSynchronization_SyncTag = 18;
    pub const kStartupObjectCache: VisitorSynchronization_SyncTag = 19;
    pub const kStringTable: VisitorSynchronization_SyncTag = 20;
    pub const kStrongRootList: VisitorSynchronization_SyncTag = 21;
    pub const kStrongRoots: VisitorSynchronization_SyncTag = 22;
    pub const kThreadManager: VisitorSynchronization_SyncTag = 23;
    pub const kTracedHandles: VisitorSynchronization_SyncTag = 24;
    pub const kWeakRoots: VisitorSynchronization_SyncTag = 25;
    pub const kWriteBarrier: VisitorSynchronization_SyncTag = 26;
    pub const kNumberOfSyncTags: VisitorSynchronization_SyncTag = 27;
}

pub type Root = i32;
pub mod root {
    pub const kBootstrapper: i32 = 0;
    pub const kBuiltins: i32 = 1;
    pub const kClientHeap: i32 = 2;
    pub const kCodeFlusher: i32 = 3;
    pub const kCompilationCache: i32 = 4;
    pub const kDebug: i32 = 5;
    pub const kExtensions: i32 = 6;
    pub const kEternalHandles: i32 = 7;
    pub const kExternalStringsTable: i32 = 8;
    pub const kGlobalHandles: i32 = 9;
    pub const kHandleScope: i32 = 10;
    pub const kIdentityMap: i32 = 11;
    pub const kMicroTasks: i32 = 12;
    pub const kReadOnlyRootList: i32 = 13;
    pub const kRelocatable: i32 = 14;
    pub const kRetainMaps: i32 = 15;
    pub const kSharedHeapObjectCache: i32 = 16;
    pub const kSmiRootList: i32 = 17;
    pub const kStackRoots: i32 = 18;
    pub const kStartupObjectCache: i32 = 19;
    pub const kStringTable: i32 = 20;
    pub const kStrongRootList: i32 = 21;
    pub const kStrongRoots: i32 = 22;
    pub const kThreadManager: i32 = 23;
    pub const kTracedHandles: i32 = 24;
    pub const kWeakRoots: i32 = 25;
    pub const kWriteBarrier: i32 = 26;
    pub const kNumberOfRoots: i32 = 27;
}

/// Abstract base class for visiting, and optionally modifying, the
/// pointers contained in roots. Used in GC and serialization/deserialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor_vtable {
    pub destroy: unsafe fn(*mut RootVisitor),
    pub delete: unsafe fn(*mut RootVisitor),
    pub VisitRootPointers: unsafe fn(*mut RootVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RootVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RootVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RootVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut RootVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RootVisitor) -> GarbageCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor {
    pub vptr: *const rt::Table,
}

pub static RootVisitor_VTABLE: rt::Const<(rt::VTable<RootVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootVisitor_vtable {
        destroy: RootVisitor::dtor,
        delete: |p0| unsafe {
            RootVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        VisitRootPointer: |p0, p1, p2, p3| unsafe { RootVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3)) },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: RootVisitor::Synchronize,
        collector: RootVisitor::collector,
    },
},));

impl RootVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const RootVisitor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        ((**(this as *const *const RootVisitor_vtable)).VisitRootPointers)(
            this,
            root,
            description,
            rt::same_bytes(p),
            rt::same_bytes(p.base.internal_op_add_u32_const_8235e(1)),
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
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Visits a running Code object and potentially its associated
    /// InstructionStream from the execution stack.
    #[inline]
    pub unsafe fn VisitRunningCode(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        // For most visitors, currently running code is no different than any other
        // on-stack pointer.
        ((**(this as *const *const RootVisitor_vtable)).VisitRootPointer)(
            this,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(istream_or_smi_zero_slot),
        );
        ((**(this as *const *const RootVisitor_vtable)).VisitRootPointer)(
            this,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(code_slot),
        );
    }

    /// Intended for serialization/deserialization checking: insert, or
    /// check for the presence of, a tag at this position in the stream.
    /// Also used for marking up GC roots in heap snapshots.
    #[inline]
    pub unsafe fn Synchronize(this: *mut Self, tag: VisitorSynchronization_SyncTag) {}

    /// The type of collector that invokes this visitor. This is used by the
    /// ConservativeStackVisitor to determine which root pointers on the stack
    /// to follow, during conservative stack scanning. For MARK_COMPACTOR (the
    /// default) all pointers are followed, whereas for young generation
    /// collectors only pointers to objects in the young generation are followed.
    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector { garbage_collector::MARK_COMPACTOR }
}

/// Abstract base class for visiting, and optionally modifying, the
/// pointers contained in Objects. Used in GC and serialization/deserialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut ObjectVisitor),
    pub delete: unsafe fn(*mut ObjectVisitor),
    pub VisitPointers: unsafe fn(*mut ObjectVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ObjectVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ObjectVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ObjectVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ObjectVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut ObjectVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ObjectVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ObjectVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ObjectVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ObjectVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ObjectVisitor, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitor {
    pub vptr: *const rt::Table,
}

pub static ObjectVisitor_VTABLE: rt::Const<(rt::VTable<ObjectVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectVisitor_vtable {
        destroy: ObjectVisitor::dtor,
        delete: |p0| unsafe {
            ObjectVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| rt::pure_virtual(),
        VisitPointers_2: |p0, p1, p2, p3| rt::pure_virtual(),
        VisitInstructionStreamPointer: |p0, p1, p2| rt::pure_virtual(),
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitCustomWeakPointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointer: |p0, p1, p2| unsafe { ObjectVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        VisitPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitCustomWeakPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCustomWeakPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::VisitEphemeron(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitCodeTarget: |p0, p1, p2| unsafe { ObjectVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2) },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe { ObjectVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2) },
        VisitExternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalReference(p0, rt::same_bytes(p1), p2)
        },
        VisitInternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitInternalReference(p0, rt::same_bytes(p1), p2)
        },
        VisitOffHeapTarget: |p0, p1, p2| unsafe { ObjectVisitor::VisitOffHeapTarget(p0, rt::same_bytes(p1), p2) },
        VisitExternalPointer: |p0, p1, p2| unsafe { ObjectVisitor::VisitExternalPointer(p0, rt::same_bytes(p1), p2) },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe { ObjectVisitor::VisitMapPointer(p0, rt::same_bytes(p1)) },
    },
},));

impl ObjectVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ObjectVisitor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Custom weak pointers must be ignored by the GC but not other
    /// visitors. They're used for e.g., lists that are recreated after GC. The
    /// default implementation treats them as strong pointers. Visitors who want to
    /// ignore them must override this function with empty.
    #[inline]
    pub unsafe fn VisitCustomWeakPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitor_vtable)).VisitPointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(start),
            rt::same_bytes(end),
        );
    }

    /// Handy shorthand for visiting a single pointer.
    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        ((**(this as *const *const ObjectVisitor_vtable)).VisitPointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(p),
            rt::same_bytes(p.base.internal_op_add_u32_const_c2153(1)),
        );
    }

    #[inline]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        ((**(this as *const *const ObjectVisitor_vtable)).VisitPointers_2)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(p),
            rt::same_bytes(p.base.internal_op_add_u32_const_28566(1)),
        );
    }

    #[inline]
    pub unsafe fn VisitCustomWeakPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        ((**(this as *const *const ObjectVisitor_vtable)).VisitCustomWeakPointers)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(p),
            rt::same_bytes(p.base.internal_op_add_u32_const_c2153(1)),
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
        ((**(this as *const *const ObjectVisitor_vtable)).VisitPointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(key),
        );
        ((**(this as *const *const ObjectVisitor_vtable)).VisitPointer)(
            this,
            rt::same_bytes(host),
            rt::same_bytes(value),
        );
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitExternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitInternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    /// TODO(ishell): rename to VisitBuiltinEntry.
    #[inline]
    pub unsafe fn VisitOffHeapTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {}

    /// Same as `VisitExternalPointer` with the difference that the slot's contents
    /// are known to be managed by `CppHeap`.
    #[inline]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {}

    #[inline]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
    }

    #[inline]
    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {}

    #[inline]
    pub unsafe fn VisitJSDispatchTableEntry(
        this: *mut Self,
        host: Tagged_HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
    }

    #[inline]
    pub unsafe fn VisitJSDispatchTableEntry_Tagged_InstructionStream(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        ((**(this as *const *const ObjectVisitor_vtable)).VisitJSDispatchTableEntry)(
            this,
            rt::same_bytes(internal_Cast_T_SourceLocation_520_00f89::<InstructionStream>(
                host,
                SourceLocation::CurrentIfDebug(),
            )),
            rt::same_bytes(handle),
        );
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// Helper version of ObjectVisitor that also takes care of caching base values
/// of the main pointer compression cage and for the code cage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorWithCageBases {
    pub base: ObjectVisitor,
    pub cage_base_: PtrComprCageBase,
    pub code_cage_base_: PtrComprCageBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVisitorWithCageBases_vtable {
    pub destroy: unsafe fn(*mut ObjectVisitorWithCageBases),
    pub delete: unsafe fn(*mut ObjectVisitorWithCageBases),
    pub VisitPointers: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ObjectVisitorWithCageBases, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ObjectVisitorWithCageBases, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ObjectVisitorWithCageBases, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ObjectVisitorWithCageBases, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ObjectVisitorWithCageBases, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ObjectVisitorWithCageBases, usize),
}

pub static ObjectVisitorWithCageBases_VTABLE: rt::Const<(rt::VTable<ObjectVisitorWithCageBases_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectVisitorWithCageBases_vtable {
            destroy: ObjectVisitorWithCageBases::dtor,
            delete: |p0| unsafe {
                ObjectVisitorWithCageBases::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| rt::pure_virtual(),
            VisitPointers_2: |p0, p1, p2, p3| rt::pure_virtual(),
            VisitInstructionStreamPointer: |p0, p1, p2| rt::pure_virtual(),
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCodeTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitEmbeddedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                ObjectVisitor::VisitMapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
            },
        },
    },));

impl ObjectVisitorWithCageBases {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectVisitor::dtor(this as *mut ObjectVisitor); }

    /// The pointer compression cage base value used for decompression of all
    /// tagged values except references to InstructionStream objects.
    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> PtrComprCageBase { (*this).cage_base_ }

    /// The pointer compression cage base value used for decompression of
    /// references to InstructionStream objects.
    #[inline]
    pub unsafe fn code_cage_base(this: *const Self) -> PtrComprCageBase { (*this).code_cage_base_ }
}

/// A wrapper class for root visitors that are used by client isolates during a
/// shared garbage collection. The wrapped visitor only visits heap objects in
/// the shared spaces and ignores everything else.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientRootVisitor {
    pub base: RootVisitor,
    pub actual_visitor_: *mut RootVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientRootVisitor_vtable {
    pub destroy: unsafe fn(*mut ClientRootVisitor),
    pub delete: unsafe fn(*mut ClientRootVisitor),
    pub VisitRootPointers: unsafe fn(*mut ClientRootVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ClientRootVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ClientRootVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ClientRootVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut ClientRootVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ClientRootVisitor) -> GarbageCollector,
}

pub static ClientRootVisitor_VTABLE: rt::Const<(rt::VTable<ClientRootVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClientRootVisitor_vtable {
            destroy: ClientRootVisitor::dtor,
            delete: |p0| unsafe {
                ClientRootVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ClientRootVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ClientRootVisitor::VisitCompressedRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                ClientRootVisitor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: ClientRootVisitor::Synchronize,
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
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
    pub actual_visitor_: *mut ObjectVisitorWithCageBases,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut ClientObjectVisitor),
    pub delete: unsafe fn(*mut ClientObjectVisitor),
    pub VisitPointers: unsafe fn(*mut ClientObjectVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ClientObjectVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ClientObjectVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ClientObjectVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ClientObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ClientObjectVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut ClientObjectVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ClientObjectVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ClientObjectVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ClientObjectVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ClientObjectVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ClientObjectVisitor, usize),
}

pub static ClientObjectVisitor_VTABLE: rt::Const<(rt::VTable<ClientObjectVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClientObjectVisitor_vtable {
            destroy: ClientObjectVisitor::dtor,
            delete: |p0| unsafe {
                ClientObjectVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ClientObjectVisitor::VisitPointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ClientObjectVisitor::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                ClientObjectVisitor::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ClientObjectVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe { ClientObjectVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2) },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                ClientObjectVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe { ClientObjectVisitor::VisitMapPointer(p0, rt::same_bytes(p1)) },
        },
    },));
