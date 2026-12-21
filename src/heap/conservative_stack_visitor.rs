// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/conservative-stack-visitor-inl.h, src/heap/conservative-stack-visitor.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::src::base::address_region::AddressRegion;
use crate::src::common::globals::{PtrComprCageBase, RELAXED_LOAD};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::MinorMSConservativeStackVisitor;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::scavenger::YoungGenerationConservativeStackVisitor;
use crate::src::objects::heap_object;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_free_space_or_filler;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor};
use rt::{Place as _, Ptr, Text as _};

/// `ConcreteVisitor` must implement the following methods:
/// 1) FilterPage(const MemoryChunk*) - returns true if a page may contain
///    interesting objects for the GC (e.g. a young page in a young gen GC).
/// 2) FilterLargeObject(Tagged<HeapObject>, MapWord) - returns true if the
///    object should be handled by conservative stack scanning.
/// 3) FilterNormalObject(Tagged<HeapObject>, MapWord, MarkingBitmap*) - returns
/// true if the
///    object should be handled by conservative stack scanning.
/// 4) handle_object_found(Tagged<HeapObject>, size_t, MarkingBitmap*) - Callback
/// whenever
///    FindBasePtr finds a new object.
/// 5) OnlyScanMainV8Heap() - returns true if the visitor does not handle the
/// external code and trusted spaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase<ConcreteVisitor> {
    pub base: StackVisitor,
    /// The "interesting" cages where we conservatively scan pointers are:
    /// - The regular cage for the V8 heap.
    /// - The cage used for code objects, if an external code space is used.
    /// - The trusted space cage.
    pub cage_base: PtrComprCageBase,
    pub code_cage_base: PtrComprCageBase,
    pub code_address_region: AddressRegion,
    pub trusted_cage_base: PtrComprCageBase,
    pub root_visitor: Ptr<RootVisitor>,
    pub allocator: Ptr<MemoryAllocator>,
    pub _of: PhantomData<ConcreteVisitor>,
}

rt::derives!([ConcreteVisitor: Copy] ConservativeStackVisitorBase<ConcreteVisitor>, base: StackVisitor);

impl<ConcreteVisitor: Copy> ConservativeStackVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn destroy(&self) { StackVisitor::destroy(self); }

    /// This method finds an object header based on a `maybe_inner_ptr`. It returns
    /// `NULL_ADDRESS` if the parameter does not point to (the interior of) a valid
    /// heap object. The allocator field is used to provide the set of valid heap
    /// pages. The collector field is used to determine which kind of heap objects
    /// we are interested in. For MARK_COMPACTOR all heap objects are considered,
    /// whereas for young generation collectors we only consider objects in the
    /// young generation.
    pub unsafe fn find_base_ptr(&self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize
    where
        ConcreteVisitor: FilterPage + FilterLargeObject + FilterNormalObject,
    {
        // DCHECK(IsInterestingCage(cage_base));
        // Check if the pointer is contained by a normal or large page owned by this
        // heap. Bail out if it is not.
        // TODO(379788114): Consider introducing a bloom filter for pages.
        let chunk = self.allocator.lookup_chunk_containing_address_in_safepoint(maybe_inner_ptr);
        if chunk.is_null() {
            return NULL_ADDRESS;
        }
        // This code can run from the shared heap isolate and the slot may point
        // into a client heap isolate, so ignore the isolate check.
        let chunk_metadata = chunk.metadata_no_isolate_check();
        // DCHECK(chunk_metadata->Contains(maybe_inner_ptr));
        if !<ConcreteVisitor as FilterPage>::filter_page(chunk) {
            return NULL_ADDRESS;
        }
        // If it is contained in a large page, we want to mark the only object on it.
        if chunk_metadata.is_large() {
            // This could be simplified if we could guarantee that there are no free
            // space or filler objects in large pages. A few cctests violate this now.
            let obj = chunk_metadata.cast::<LargePage>().get_object();
            let map_word = obj.map_word(RELAXED_LOAD);
            return if !<ConcreteVisitor as FilterLargeObject>::filter_large_object(obj, map_word)
                || is_free_space_or_filler(map_word.to_map())
            {
                NULL_ADDRESS
            } else {
                obj.address()
            };
        }
        // Otherwise, we have a pointer inside a normal page.
        let page = chunk_metadata.cast::<NormalPage>();
        // Try to find the address of a previous valid object on this page.
        let mut base_ptr = MarkingBitmap::find_previous_valid_object(page, maybe_inner_ptr);
        // Iterate through the objects in the page forwards, until we find the object
        // containing maybe_inner_ptr.
        // DCHECK_LE(base_ptr, maybe_inner_ptr);
        let bitmap = page.marking_bitmap();
        loop {
            let obj = HeapObject::from_address(base_ptr);
            let map_word = obj.map_word(RELAXED_LOAD);
            if !<ConcreteVisitor as FilterNormalObject>::filter_normal_object(obj, map_word, bitmap) {
                return NULL_ADDRESS;
            }
            let map = map_word.to_map();
            // If the following check ever fails, this most probably means that the page
            // is not iterable and that we have missed some `Heap::make_heap_iterable`
            // before invoking CSS.
            // DCHECK(Is<Map>(map));
            let size = obj.size_from_map(map);
            // DCHECK_LT(0, size);
            if maybe_inner_ptr < base_ptr.wrapping_add(size as usize) {
                return if heap_object::is_free_space_or_filler(obj) { NULL_ADDRESS } else { base_ptr };
            }
            base_ptr = base_ptr.wrapping_add(size as usize);
            // DCHECK_LT(base_ptr, page->area_end());
        }
    }

    pub unsafe fn visit_pointer(&self, pointer: Ptr<rt::c_void>)
    where
        Self: FindBasePtr,
    {
        let address = pointer.raw() as usize;
        V8HeapCompressionScheme::process_intermediate_pointers(address, move |ptr: usize| {
            self.visit_conservatively_if_pointer(ptr, self.cage_base);
        });
    }

    pub unsafe fn visit_conservatively_if_pointer(&self, address: usize, cage_base: PtrComprCageBase)
    where
        Self: FindBasePtr,
    {
        // Bail out immediately if the pointer is not in the space managed by the
        // allocator.
        if self.allocator.is_outside_allocated_space(address) {
            // DCHECK_EQ(nullptr, allocator->lookup_chunk_containing_address_in_safepoint(address));
            return;
        }
        // Proceed with inner-pointer resolution.
        let base_ptr = <Self as FindBasePtr>::find_base_ptr(self, address, cage_base);
        if base_ptr == NULL_ADDRESS {
            return;
        }
        let obj = HeapObject::from_address(base_ptr);
        let mut root = TaggedObject::from_tagged_impl(obj.base);
        // DCHECK_NOT_NULL(root_visitor);
        self.root_visitor.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_object(root.p().cast()),
        );
        // Check that the root visitor did not modify the root slot.
        // DCHECK_EQ(root, obj);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBaseVtable<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut ConservativeStackVisitorBase<ConcreteVisitor>),
    pub visit_pointer: unsafe fn(*mut ConservativeStackVisitorBase<ConcreteVisitor>, *const rt::c_void),
    pub _of: PhantomData<ConcreteVisitor>,
}

pub static CONSERVATIVE_STACK_VISITOR_BASE_MINOR_MS_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBaseVtable<MinorMSConservativeStackVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorBaseVtable::<MinorMSConservativeStackVisitor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static CONSERVATIVE_STACK_VISITOR_BASE_YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBaseVtable<YoungGenerationConservativeStackVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorBaseVtable::<YoungGenerationConservativeStackVisitor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

pub static CONSERVATIVE_STACK_VISITOR_BASE_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBaseVtable<ConservativeStackVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConservativeStackVisitorBaseVtable::<ConservativeStackVisitor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer_conservative_stack_visitor(Ptr::new(p1)) },
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase<ConservativeStackVisitor>,
}

rt::derives!(ConservativeStackVisitor, base: ConservativeStackVisitorBase<ConservativeStackVisitor>);

impl ConservativeStackVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ConservativeStackVisitorBase::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, root_visitor: Ptr<RootVisitor>) -> Self {
        let mut this = Self { base: ConservativeStackVisitorBase::<Self>::new(isolate, root_visitor) };
        this.vptr = Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn filter_page(chunk: Ptr<MemoryChunk>) -> bool {
        FlagValues::STICKY_MARK_BITS.to_value() || !chunk.is_from_page()
    }

    #[inline]
    pub unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool { true }

    #[inline]
    pub unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: Ptr<MarkingBitmap>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorVtable {
    pub destroy: unsafe fn(*mut ConservativeStackVisitor),
    pub delete: unsafe fn(*mut ConservativeStackVisitor),
    pub visit_pointer: unsafe fn(*mut ConservativeStackVisitor, *const rt::c_void),
}

impl rt::Destroy for ConservativeStackVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConservativeStackVisitor) { ConservativeStackVisitor::destroy(&*this) }
}

pub static CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(rt::VTable<ConservativeStackVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConservativeStackVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeStackVisitorBase<ConservativeStackVisitor>)
                    .visit_pointer_conservative_stack_visitor(Ptr::new(p1))
            },
        },
    },));

rt::forward!(ConservativeStackVisitor as FilterPage: filter_page(chunk: Ptr<MemoryChunk>) -> bool = Self::filter_page);
rt::forward!(ConservativeStackVisitor as FilterLargeObject: filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool = Self::filter_large_object);
rt::forward!(ConservativeStackVisitor as FilterNormalObject: filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: Ptr<MarkingBitmap>) -> bool = Self::filter_normal_object);

impl ConservativeStackVisitorBase<MinorMSConservativeStackVisitor> {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn new(isolate: Ptr<Isolate>, root_visitor: Ptr<RootVisitor>) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base: PtrComprCageBase::from_isolate(isolate),
            code_cage_base: PtrComprCageBase::new(isolate.code_cage_base()),
            code_address_region: *isolate.heap_mut().code_region(),
            trusted_cage_base: PtrComprCageBase::new(isolate.trusted_cage_base()),
            root_visitor,
            allocator: isolate.heap_mut().memory_allocator_mut(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_BASE_MINOR_MS_CONSERVATIVE_STACK_VISITOR_VTABLE));
        this
    }
}

impl ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor> {
    pub unsafe fn new(isolate: Ptr<Isolate>, root_visitor: Ptr<RootVisitor>) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base: PtrComprCageBase::from_isolate(isolate),
            code_cage_base: PtrComprCageBase::new(isolate.code_cage_base()),
            code_address_region: *isolate.heap_mut().code_region(),
            trusted_cage_base: PtrComprCageBase::new(isolate.trusted_cage_base()),
            root_visitor,
            allocator: isolate.heap_mut().memory_allocator_mut(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_BASE_YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE));
        this
    }

    pub unsafe fn find_base_ptr_young_generation_conservative_stack_visitor(
        &self,
        maybe_inner_ptr: usize,
        cage_base: PtrComprCageBase,
    ) -> usize {
        // DCHECK(IsInterestingCage(cage_base));
        // Check if the pointer is contained by a normal or large page owned by this
        // heap. Bail out if it is not.
        // TODO(379788114): Consider introducing a bloom filter for pages.
        let chunk = self.allocator.lookup_chunk_containing_address_in_safepoint(maybe_inner_ptr);
        if chunk.is_null() {
            return NULL_ADDRESS;
        }
        // This code can run from the shared heap isolate and the slot may point
        // into a client heap isolate, so ignore the isolate check.
        let chunk_metadata = chunk.metadata_no_isolate_check();
        // DCHECK(chunk_metadata->Contains(maybe_inner_ptr));
        if !YoungGenerationConservativeStackVisitor::filter_page(chunk) {
            return NULL_ADDRESS;
        }
        // If it is contained in a large page, we want to mark the only object on it.
        if chunk_metadata.is_large() {
            // This could be simplified if we could guarantee that there are no free
            // space or filler objects in large pages. A few cctests violate this now.
            let obj = chunk_metadata.cast::<LargePage>().get_object();
            let map_word = obj.map_word(RELAXED_LOAD);
            return if !YoungGenerationConservativeStackVisitor::filter_large_object(obj, map_word)
                || is_free_space_or_filler(map_word.to_map())
            {
                NULL_ADDRESS
            } else {
                obj.address()
            };
        }
        // Otherwise, we have a pointer inside a normal page.
        let page = chunk_metadata.cast::<NormalPage>();
        // Try to find the address of a previous valid object on this page.
        let mut base_ptr = MarkingBitmap::find_previous_valid_object(page, maybe_inner_ptr);
        // Iterate through the objects in the page forwards, until we find the object
        // containing maybe_inner_ptr.
        // DCHECK_LE(base_ptr, maybe_inner_ptr);
        let bitmap = page.marking_bitmap();
        loop {
            let obj = HeapObject::from_address(base_ptr);
            let map_word = obj.map_word(RELAXED_LOAD);
            if !YoungGenerationConservativeStackVisitor::filter_normal_object(obj, map_word, bitmap) {
                return NULL_ADDRESS;
            }
            let map = map_word.to_map();
            // If the following check ever fails, this most probably means that the page
            // is not iterable and that we have missed some `Heap::make_heap_iterable`
            // before invoking CSS.
            // DCHECK(Is<Map>(map));
            let size = obj.size_from_map(map);
            // DCHECK_LT(0, size);
            if maybe_inner_ptr < base_ptr.wrapping_add(size as usize) {
                YoungGenerationConservativeStackVisitor::handle_object_found(obj, size as usize, bitmap);
                return if heap_object::is_free_space_or_filler(obj) { NULL_ADDRESS } else { base_ptr };
            }
            base_ptr = base_ptr.wrapping_add(size as usize);
            // DCHECK_LT(base_ptr, page->area_end());
        }
    }
}

impl ConservativeStackVisitorBase<ConservativeStackVisitor> {
    pub unsafe fn new(isolate: Ptr<Isolate>, root_visitor: Ptr<RootVisitor>) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base: PtrComprCageBase::from_isolate(isolate),
            code_cage_base: PtrComprCageBase::new(isolate.code_cage_base()),
            code_address_region: *isolate.heap_mut().code_region(),
            trusted_cage_base: PtrComprCageBase::new(isolate.trusted_cage_base()),
            root_visitor,
            allocator: isolate.heap_mut().memory_allocator_mut(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CONSERVATIVE_STACK_VISITOR_BASE_CONSERVATIVE_STACK_VISITOR_VTABLE));
        this
    }

    pub unsafe fn visit_pointer_conservative_stack_visitor(&self, pointer: Ptr<rt::c_void>) {
        let address = pointer.raw() as usize;
        V8HeapCompressionScheme::process_intermediate_pointers(address, move |ptr: usize| {
            self.visit_conservatively_if_pointer(ptr, self.cage_base);
        });
        ExternalCodeCompressionScheme::process_intermediate_pointers(address, move |ptr: usize| {
            self.visit_conservatively_if_pointer(ptr, self.code_cage_base);
        });
        TrustedSpaceCompressionScheme::process_intermediate_pointers(address, move |ptr: usize| {
            self.visit_conservatively_if_pointer(ptr, self.trusted_cage_base);
        });
    }
}

pub trait FilterPage: Sized {
    unsafe fn filter_page(chunk: Ptr<MemoryChunk>) -> bool;
}

pub trait FilterLargeObject: Sized {
    unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool;
}

pub trait FilterNormalObject: Sized {
    unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: Ptr<MarkingBitmap>) -> bool;
}

rt::forward!(ConservativeStackVisitorBase<MinorMSConservativeStackVisitor> as FindBasePtr: find_base_ptr(&self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize = Self::find_base_ptr);
rt::forward!(ConservativeStackVisitorBase<ConservativeStackVisitor> as FindBasePtr: find_base_ptr(&self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize = Self::find_base_ptr);
rt::forward!(ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor> as FindBasePtr: find_base_ptr(&self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize = Self::find_base_ptr_young_generation_conservative_stack_visitor);

pub trait FindBasePtr: Sized {
    unsafe fn find_base_ptr(&self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize;
}
