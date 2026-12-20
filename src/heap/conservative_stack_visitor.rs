// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/conservative-stack-visitor-inl.h, src/heap/conservative-stack-visitor.h

use crate::include::v8_internal::kNullAddress;
use crate::src::base::address_region::AddressRegion;
use crate::src::common::globals::{PtrComprCageBase, kRelaxedLoad};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::MinorMSConservativeStackVisitor;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::scavenger::YoungGenerationConservativeStackVisitor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::IsFreeSpaceOrFiller;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Map, Tagged_Object};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};

impl ConservativeStackVisitorBase_MinorMSConservativeStackVisitor {
    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base_: PtrComprCageBase::new_Isolate_ptr(isolate),
            code_cage_base_: PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
            code_address_region_: *Heap::code_region(Isolate::heap(isolate)),
            trusted_cage_base_: PtrComprCageBase::new(Isolate::trusted_cage_base(isolate)),
            root_visitor_: root_visitor,
            allocator_: Heap::memory_allocator(Isolate::heap(isolate)),
        };
        this.base.vptr = &raw const ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }
}

impl ConservativeStackVisitorBase_50d8 {
    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base_: PtrComprCageBase::new_Isolate_ptr(isolate),
            code_cage_base_: PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
            code_address_region_: *Heap::code_region(Isolate::heap(isolate)),
            trusted_cage_base_: PtrComprCageBase::new(Isolate::trusted_cage_base(isolate)),
            root_visitor_: root_visitor,
            allocator_: Heap::memory_allocator(Isolate::heap(isolate)),
        };
        this.base.vptr = &raw const ConservativeStackVisitorBase_50d8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ConservativeStackVisitorBase_ConservativeStackVisitor {
    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base_: PtrComprCageBase::new_Isolate_ptr(isolate),
            code_cage_base_: PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
            code_address_region_: *Heap::code_region(Isolate::heap(isolate)),
            trusted_cage_base_: PtrComprCageBase::new(Isolate::trusted_cage_base(isolate)),
            root_visitor_: root_visitor,
            allocator_: Heap::memory_allocator(Isolate::heap(isolate)),
        };
        this.base.vptr =
            &raw const ConservativeStackVisitorBase_ConservativeStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ConservativeStackVisitorBase_MinorMSConservativeStackVisitor {
    pub unsafe fn FindBasePtr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize {
        // Check if the pointer is contained by a normal or large page owned by this
        // heap. Bail out if it is not.
        // TODO(379788114): Consider introducing a bloom filter for pages.
        let chunk = MemoryAllocator::LookupChunkContainingAddressInSafepoint((*this).allocator_, maybe_inner_ptr);
        if chunk.is_null() {
            return kNullAddress;
        }
        // This code can run from the shared heap isolate and the slot may point
        // into a client heap isolate, so ignore the isolate check.
        let chunk_metadata = MemoryChunk::MetadataNoIsolateCheck_const(chunk);
        if !MinorMSConservativeStackVisitor::FilterPage(chunk) {
            return kNullAddress;
        }
        // If it is contained in a large page, we want to mark the only object on it.
        if BasePage::is_large(chunk_metadata) {
            // This could be simplified if we could guarantee that there are no free
            // space or filler objects in large pages. A few cctests violate this now.
            let obj = LargePage::GetObject(chunk_metadata as *const LargePage);
            let map_word = HeapObject::map_word_RelaxedLoadTag(obj.op_arrow(), kRelaxedLoad);
            return if !MinorMSConservativeStackVisitor::FilterLargeObject(obj, map_word)
                || IsFreeSpaceOrFiller(map_word.ToMap())
            {
                kNullAddress
            } else {
                obj.address()
            };
        }
        // Otherwise, we have a pointer inside a normal page.
        let page = chunk_metadata as *const NormalPage;
        // Try to find the address of a previous valid object on this page.
        let mut base_ptr = MarkingBitmap::FindPreviousValidObject(page, maybe_inner_ptr);
        let bitmap = MutablePage::marking_bitmap_const(page as *const MutablePage) as *mut MarkingBitmap;
        loop {
            let obj = HeapObject::FromAddress(base_ptr);
            let map_word = HeapObject::map_word_RelaxedLoadTag(obj.op_arrow(), kRelaxedLoad);
            if !MinorMSConservativeStackVisitor::FilterNormalObject(obj, map_word, bitmap) {
                return kNullAddress;
            }
            let map: Tagged_Map = map_word.ToMap();
            let size = HeapObject::SizeFromMap(obj.op_arrow(), map);
            if maybe_inner_ptr < base_ptr.wrapping_add(size as usize) {
                return if crate::src::objects::heap_object::IsFreeSpaceOrFiller(obj) {
                    kNullAddress
                } else {
                    base_ptr
                };
            }
            base_ptr = base_ptr.wrapping_add(size as usize);
        }
    }
}

impl ConservativeStackVisitorBase_50d8 {
    pub unsafe fn FindBasePtr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize {
        // Check if the pointer is contained by a normal or large page owned by this
        // heap. Bail out if it is not.
        // TODO(379788114): Consider introducing a bloom filter for pages.
        let chunk = MemoryAllocator::LookupChunkContainingAddressInSafepoint((*this).allocator_, maybe_inner_ptr);
        if chunk.is_null() {
            return kNullAddress;
        }
        // This code can run from the shared heap isolate and the slot may point
        // into a client heap isolate, so ignore the isolate check.
        let chunk_metadata = MemoryChunk::MetadataNoIsolateCheck_const(chunk);
        if !YoungGenerationConservativeStackVisitor::FilterPage(chunk) {
            return kNullAddress;
        }
        // If it is contained in a large page, we want to mark the only object on it.
        if BasePage::is_large(chunk_metadata) {
            // This could be simplified if we could guarantee that there are no free
            // space or filler objects in large pages. A few cctests violate this now.
            let obj = LargePage::GetObject(chunk_metadata as *const LargePage);
            let map_word = HeapObject::map_word_RelaxedLoadTag(obj.op_arrow(), kRelaxedLoad);
            return if !YoungGenerationConservativeStackVisitor::FilterLargeObject(obj, map_word)
                || IsFreeSpaceOrFiller(map_word.ToMap())
            {
                kNullAddress
            } else {
                obj.address()
            };
        }
        // Otherwise, we have a pointer inside a normal page.
        let page = chunk_metadata as *const NormalPage;
        // Try to find the address of a previous valid object on this page.
        let mut base_ptr = MarkingBitmap::FindPreviousValidObject(page, maybe_inner_ptr);
        let bitmap = MutablePage::marking_bitmap_const(page as *const MutablePage) as *mut MarkingBitmap;
        loop {
            let obj = HeapObject::FromAddress(base_ptr);
            let map_word = HeapObject::map_word_RelaxedLoadTag(obj.op_arrow(), kRelaxedLoad);
            if !YoungGenerationConservativeStackVisitor::FilterNormalObject(obj, map_word, bitmap) {
                return kNullAddress;
            }
            let map: Tagged_Map = map_word.ToMap();
            let size = HeapObject::SizeFromMap(obj.op_arrow(), map);
            if maybe_inner_ptr < base_ptr.wrapping_add(size as usize) {
                YoungGenerationConservativeStackVisitor::HandleObjectFound(obj, size as usize, bitmap);
                return if crate::src::objects::heap_object::IsFreeSpaceOrFiller(obj) {
                    kNullAddress
                } else {
                    base_ptr
                };
            }
            base_ptr = base_ptr.wrapping_add(size as usize);
        }
    }
}

impl ConservativeStackVisitorBase_ConservativeStackVisitor {
    pub unsafe fn FindBasePtr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize {
        // Check if the pointer is contained by a normal or large page owned by this
        // heap. Bail out if it is not.
        // TODO(379788114): Consider introducing a bloom filter for pages.
        let chunk = MemoryAllocator::LookupChunkContainingAddressInSafepoint((*this).allocator_, maybe_inner_ptr);
        if chunk.is_null() {
            return kNullAddress;
        }
        // This code can run from the shared heap isolate and the slot may point
        // into a client heap isolate, so ignore the isolate check.
        let chunk_metadata = MemoryChunk::MetadataNoIsolateCheck_const(chunk);
        if !ConservativeStackVisitor::FilterPage(chunk) {
            return kNullAddress;
        }
        // If it is contained in a large page, we want to mark the only object on it.
        if BasePage::is_large(chunk_metadata) {
            // This could be simplified if we could guarantee that there are no free
            // space or filler objects in large pages. A few cctests violate this now.
            let obj = LargePage::GetObject(chunk_metadata as *const LargePage);
            let map_word = HeapObject::map_word_RelaxedLoadTag(obj.op_arrow(), kRelaxedLoad);
            return if !ConservativeStackVisitor::FilterLargeObject(obj, map_word)
                || IsFreeSpaceOrFiller(map_word.ToMap())
            {
                kNullAddress
            } else {
                obj.address()
            };
        }
        // Otherwise, we have a pointer inside a normal page.
        let page = chunk_metadata as *const NormalPage;
        // Try to find the address of a previous valid object on this page.
        let mut base_ptr = MarkingBitmap::FindPreviousValidObject(page, maybe_inner_ptr);
        let bitmap = MutablePage::marking_bitmap_const(page as *const MutablePage) as *mut MarkingBitmap;
        loop {
            let obj = HeapObject::FromAddress(base_ptr);
            let map_word = HeapObject::map_word_RelaxedLoadTag(obj.op_arrow(), kRelaxedLoad);
            if !ConservativeStackVisitor::FilterNormalObject(obj, map_word, bitmap) {
                return kNullAddress;
            }
            let map: Tagged_Map = map_word.ToMap();
            let size = HeapObject::SizeFromMap(obj.op_arrow(), map);
            if maybe_inner_ptr < base_ptr.wrapping_add(size as usize) {
                return if crate::src::objects::heap_object::IsFreeSpaceOrFiller(obj) {
                    kNullAddress
                } else {
                    base_ptr
                };
            }
            base_ptr = base_ptr.wrapping_add(size as usize);
        }
    }
}

impl ConservativeStackVisitorBase_MinorMSConservativeStackVisitor {
    pub unsafe fn VisitPointer(this: *mut Self, pointer: *const rt::c_void) {
        let address = pointer as *mut rt::c_void as usize;
        V8HeapCompressionScheme::internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_0b8f1(
            address,
            ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VisitPointer_Lambda { this_: this },
        );
    }
}

impl ConservativeStackVisitorBase_50d8 {
    pub unsafe fn VisitPointer(this: *mut Self, pointer: *const rt::c_void) {
        let address = pointer as *mut rt::c_void as usize;
        V8HeapCompressionScheme::internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_dff77(
            address,
            ConservativeStackVisitorBase_50d8_VisitPointer_Lambda { this_: this },
        );
    }
}

impl ConservativeStackVisitorBase_ConservativeStackVisitor {
    pub unsafe fn VisitPointer(this: *mut Self, pointer: *const rt::c_void) {
        let address = pointer as *mut rt::c_void as usize;
        V8HeapCompressionScheme::internal_ProcessIntermediatePointers_Lambda_usize_Lambda_135_fd7d3(
            address,
            ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_139 { this_: this },
        );
        ExternalCodeCompressionScheme::ProcessIntermediatePointers_Lambda(
            address,
            ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145 { this_: this },
        );
        TrustedSpaceCompressionScheme::ProcessIntermediatePointers_Lambda(
            address,
            ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_50d8_VisitPointer_Lambda {
    pub this_: *mut ConservativeStackVisitorBase_50d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_139 {
    pub this_: *mut ConservativeStackVisitorBase_ConservativeStackVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VisitPointer_Lambda {
    pub this_: *mut ConservativeStackVisitorBase_MinorMSConservativeStackVisitor,
}

impl ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VisitPointer_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBase_MinorMSConservativeStackVisitor::VisitConservativelyIfPointer(
            (*this).this_,
            ptr,
            (*(*this).this_).cage_base_,
        );
    }
}

impl ConservativeStackVisitorBase_50d8_VisitPointer_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBase_50d8::VisitConservativelyIfPointer(
            (*this).this_,
            ptr,
            (*(*this).this_).cage_base_,
        );
    }
}

impl ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_139 {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBase_ConservativeStackVisitor::VisitConservativelyIfPointer(
            (*this).this_,
            ptr,
            (*(*this).this_).cage_base_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145 {
    pub this_: *mut ConservativeStackVisitorBase_ConservativeStackVisitor,
}

impl ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_145 {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBase_ConservativeStackVisitor::VisitConservativelyIfPointer(
            (*this).this_,
            ptr,
            (*(*this).this_).code_cage_base_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151 {
    pub this_: *mut ConservativeStackVisitorBase_ConservativeStackVisitor,
}

impl ConservativeStackVisitorBase_ConservativeStackVisitor_VisitPointer_Lambda_151 {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBase_ConservativeStackVisitor::VisitConservativelyIfPointer(
            (*this).this_,
            ptr,
            (*(*this).this_).trusted_cage_base_,
        );
    }
}

impl ConservativeStackVisitorBase_MinorMSConservativeStackVisitor {
    pub unsafe fn VisitConservativelyIfPointer(this: *mut Self, address: usize, cage_base: PtrComprCageBase) {
        // Bail out immediately if the pointer is not in the space managed by the
        // allocator.
        if MemoryAllocator::IsOutsideAllocatedSpace((*this).allocator_, address) {
            return;
        }
        // Proceed with inner-pointer resolution.
        let base_ptr = Self::FindBasePtr(this, address, cage_base);
        if base_ptr == kNullAddress {
            return;
        }
        let obj = HeapObject::FromAddress(base_ptr);
        let mut root = Tagged_Object::new_TaggedImpl_1_usize(obj.base);
        ((**((*this).root_visitor_ as *const *const RootVisitor_vtable)).VisitRootPointer)(
            (*this).root_visitor_,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut root as *mut TaggedImpl_1_usize)),
        );
    }
}

impl ConservativeStackVisitorBase_50d8 {
    pub unsafe fn VisitConservativelyIfPointer(this: *mut Self, address: usize, cage_base: PtrComprCageBase) {
        // Bail out immediately if the pointer is not in the space managed by the
        // allocator.
        if MemoryAllocator::IsOutsideAllocatedSpace((*this).allocator_, address) {
            return;
        }
        // Proceed with inner-pointer resolution.
        let base_ptr = Self::FindBasePtr(this, address, cage_base);
        if base_ptr == kNullAddress {
            return;
        }
        let obj = HeapObject::FromAddress(base_ptr);
        let mut root = Tagged_Object::new_TaggedImpl_1_usize(obj.base);
        ((**((*this).root_visitor_ as *const *const RootVisitor_vtable)).VisitRootPointer)(
            (*this).root_visitor_,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut root as *mut TaggedImpl_1_usize)),
        );
    }
}

impl ConservativeStackVisitorBase_ConservativeStackVisitor {
    pub unsafe fn VisitConservativelyIfPointer(this: *mut Self, address: usize, cage_base: PtrComprCageBase) {
        // Bail out immediately if the pointer is not in the space managed by the
        // allocator.
        if MemoryAllocator::IsOutsideAllocatedSpace((*this).allocator_, address) {
            return;
        }
        // Proceed with inner-pointer resolution.
        let base_ptr = Self::FindBasePtr(this, address, cage_base);
        if base_ptr == kNullAddress {
            return;
        }
        let obj = HeapObject::FromAddress(base_ptr);
        let mut root = Tagged_Object::new_TaggedImpl_1_usize(obj.base);
        ((**((*this).root_visitor_ as *const *const RootVisitor_vtable)).VisitRootPointer)(
            (*this).root_visitor_,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut root as *mut TaggedImpl_1_usize)),
        );
    }
}

// `ConcreteVisitor` must implement the following methods:
// 1) FilterPage(const MemoryChunk*) - returns true if a page may contain
//    interesting objects for the GC (e.g. a young page in a young gen GC).
// 2) FilterLargeObject(Tagged<HeapObject>, MapWord) - returns true if the
//    object should be handled by conservative stack scanning.
// 3) FilterNormalObject(Tagged<HeapObject>, MapWord, MarkingBitmap*) - returns
// true if the
//    object should be handled by conservative stack scanning.
// 4) HandleObjectFound(Tagged<HeapObject>, size_t, MarkingBitmap*) - Callback
// whenever
//    FindBasePtr finds a new object.
// 5) OnlyScanMainV8Heap() - returns true if the visitor does not handle the
// external code and trusted spaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_MinorMSConservativeStackVisitor {
    pub base: StackVisitor,
    // The "interesting" cages where we conservatively scan pointers are:
    // - The regular cage for the V8 heap.
    // - The cage used for code objects, if an external code space is used.
    // - The trusted space cage.
    pub cage_base_: PtrComprCageBase,
    pub code_cage_base_: PtrComprCageBase,
    pub code_address_region_: AddressRegion,
    pub trusted_cage_base_: PtrComprCageBase,
    pub root_visitor_: *mut RootVisitor,
    pub allocator_: *mut MemoryAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorBase_MinorMSConservativeStackVisitor),
    pub delete: unsafe fn(*mut ConservativeStackVisitorBase_MinorMSConservativeStackVisitor),
    pub VisitPointer: unsafe fn(*mut ConservativeStackVisitorBase_MinorMSConservativeStackVisitor, *const rt::c_void),
}

pub static ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorBase_MinorMSConservativeStackVisitor_vtable {
        destroy: ConservativeStackVisitorBase_MinorMSConservativeStackVisitor::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorBase_MinorMSConservativeStackVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: ConservativeStackVisitorBase_MinorMSConservativeStackVisitor::VisitPointer,
    },
},));

impl ConservativeStackVisitorBase_MinorMSConservativeStackVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackVisitor::dtor(this as *mut StackVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_50d8 {
    pub base: StackVisitor,
    // The "interesting" cages where we conservatively scan pointers are:
    // - The regular cage for the V8 heap.
    // - The cage used for code objects, if an external code space is used.
    // - The trusted space cage.
    pub cage_base_: PtrComprCageBase,
    pub code_cage_base_: PtrComprCageBase,
    pub code_address_region_: AddressRegion,
    pub trusted_cage_base_: PtrComprCageBase,
    pub root_visitor_: *mut RootVisitor,
    pub allocator_: *mut MemoryAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_50d8_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorBase_50d8),
    pub delete: unsafe fn(*mut ConservativeStackVisitorBase_50d8),
    pub VisitPointer: unsafe fn(*mut ConservativeStackVisitorBase_50d8, *const rt::c_void),
}

pub static ConservativeStackVisitorBase_50d8_VTABLE: rt::Const<
    (rt::VTable<ConservativeStackVisitorBase_50d8_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorBase_50d8_vtable {
        destroy: ConservativeStackVisitorBase_50d8::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorBase_50d8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: ConservativeStackVisitorBase_50d8::VisitPointer,
    },
},));

impl ConservativeStackVisitorBase_50d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackVisitor::dtor(this as *mut StackVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_ConservativeStackVisitor {
    pub base: StackVisitor,
    // The "interesting" cages where we conservatively scan pointers are:
    // - The regular cage for the V8 heap.
    // - The cage used for code objects, if an external code space is used.
    // - The trusted space cage.
    pub cage_base_: PtrComprCageBase,
    pub code_cage_base_: PtrComprCageBase,
    pub code_address_region_: AddressRegion,
    pub trusted_cage_base_: PtrComprCageBase,
    pub root_visitor_: *mut RootVisitor,
    pub allocator_: *mut MemoryAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_ConservativeStackVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorBase_ConservativeStackVisitor),
    pub delete: unsafe fn(*mut ConservativeStackVisitorBase_ConservativeStackVisitor),
    pub VisitPointer: unsafe fn(*mut ConservativeStackVisitorBase_ConservativeStackVisitor, *const rt::c_void),
}

pub static ConservativeStackVisitorBase_ConservativeStackVisitor_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBase_ConservativeStackVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorBase_ConservativeStackVisitor_vtable {
        destroy: ConservativeStackVisitorBase_ConservativeStackVisitor::dtor,
        delete: |p0| unsafe {
            ConservativeStackVisitorBase_ConservativeStackVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: ConservativeStackVisitorBase_ConservativeStackVisitor::VisitPointer,
    },
},));

impl ConservativeStackVisitorBase_ConservativeStackVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackVisitor::dtor(this as *mut StackVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase_ConservativeStackVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitor),
    pub delete: unsafe fn(*mut ConservativeStackVisitor),
    pub VisitPointer: unsafe fn(*mut ConservativeStackVisitor, *const rt::c_void),
}

impl rt::Destroy for ConservativeStackVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConservativeStackVisitor) { ConservativeStackVisitor::dtor(this) }
}

pub static ConservativeStackVisitor_VTABLE: rt::Const<(rt::VTable<ConservativeStackVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeStackVisitor_vtable {
            destroy: ConservativeStackVisitor::dtor,
            delete: |p0| unsafe {
                ConservativeStackVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointer: |p0, p1| unsafe {
                ConservativeStackVisitorBase_ConservativeStackVisitor::VisitPointer(
                    p0 as *mut ConservativeStackVisitorBase_ConservativeStackVisitor,
                    p1,
                )
            },
        },
    },));

impl ConservativeStackVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConservativeStackVisitorBase_ConservativeStackVisitor::dtor(
            this as *mut ConservativeStackVisitorBase_ConservativeStackVisitor,
        );
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self { base: ConservativeStackVisitorBase_ConservativeStackVisitor::new(isolate, root_visitor) };
        this.base.base.vptr = &raw const ConservativeStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn FilterPage(chunk: *const MemoryChunk) -> bool {
        FlagValues::sticky_mark_bits.to_bool() || !MemoryChunk::IsFromPage(chunk)
    }

    #[inline]
    pub unsafe fn FilterLargeObject(p1: Tagged_HeapObject, p2: MapWord) -> bool { true }

    #[inline]
    pub unsafe fn FilterNormalObject(p1: Tagged_HeapObject, p2: MapWord, p3: *mut MarkingBitmap) -> bool { true }
}
