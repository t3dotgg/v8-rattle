// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/conservative-stack-visitor-inl.h, src/heap/conservative-stack-visitor.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::src::base::address_region::AddressRegion;
use crate::src::common::globals::{HeapObjectReferenceType, PtrComprCageBase, RELAXED_LOAD};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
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
use crate::src::objects::heap_object;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_free_space_or_filler;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable};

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
    pub root_visitor: *mut RootVisitor,
    pub allocator: *mut MemoryAllocator,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

impl ConservativeStackVisitorBase<MinorMSConservativeStackVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackVisitor::destroy(this as *mut StackVisitor); }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base: PtrComprCageBase::from_isolate(isolate),
            code_cage_base: PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
            code_address_region: *Heap::code_region(Isolate::heap(isolate)),
            trusted_cage_base: PtrComprCageBase::new(Isolate::trusted_cage_base(isolate)),
            root_visitor,
            allocator: Heap::memory_allocator(Isolate::heap(isolate)),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const CONSERVATIVE_STACK_VISITOR_BASE_MINOR_MS_CONSERVATIVE_STACK_VISITOR_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    pub unsafe fn visit_pointer(this: *mut Self, pointer: *const rt::c_void) {
        let address = pointer as *mut rt::c_void as usize;
        V8HeapCompressionSchemeImpl::<MainCage>::process_intermediate_pointers::<
            ConservativeStackVisitorBaseVisitPointerClosure<MinorMSConservativeStackVisitor>,
        >(
            address,
            ConservativeStackVisitorBaseVisitPointerClosure::<MinorMSConservativeStackVisitor> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackVisitor::destroy(this as *mut StackVisitor); }

    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base: PtrComprCageBase::from_isolate(isolate),
            code_cage_base: PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
            code_address_region: *Heap::code_region(Isolate::heap(isolate)),
            trusted_cage_base: PtrComprCageBase::new(Isolate::trusted_cage_base(isolate)),
            root_visitor,
            allocator: Heap::memory_allocator(Isolate::heap(isolate)),
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const CONSERVATIVE_STACK_VISITOR_BASE_YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    /// This method finds an object header based on a `maybe_inner_ptr`. It returns
    /// `NULL_ADDRESS` if the parameter does not point to (the interior of) a valid
    /// heap object. The allocator field is used to provide the set of valid heap
    /// pages. The collector field is used to determine which kind of heap objects
    /// we are interested in. For MARK_COMPACTOR all heap objects are considered,
    /// whereas for young generation collectors we only consider objects in the
    /// young generation.
    pub unsafe fn find_base_ptr_young_generation_conservative_stack_visitor(
        this: *const Self,
        maybe_inner_ptr: usize,
        cage_base: PtrComprCageBase,
    ) -> usize {
        // Check if the pointer is contained by a normal or large page owned by this
        // heap. Bail out if it is not.
        // TODO(379788114): Consider introducing a bloom filter for pages.
        let chunk = MemoryAllocator::lookup_chunk_containing_address_in_safepoint((*this).allocator, maybe_inner_ptr);
        if chunk.is_null() {
            return NULL_ADDRESS;
        }
        // This code can run from the shared heap isolate and the slot may point
        // into a client heap isolate, so ignore the isolate check.
        let chunk_metadata = MemoryChunk::metadata_no_isolate_check_const(chunk);
        if !YoungGenerationConservativeStackVisitor::filter_page(chunk) {
            return NULL_ADDRESS;
        }
        // If it is contained in a large page, we want to mark the only object on it.
        if BasePage::is_large(chunk_metadata) {
            // This could be simplified if we could guarantee that there are no free
            // space or filler objects in large pages. A few cctests violate this now.
            let obj = LargePage::get_object(chunk_metadata as *const LargePage);
            let map_word = HeapObject::map_word(obj.arrow(), RELAXED_LOAD);
            return if !YoungGenerationConservativeStackVisitor::filter_large_object(obj, map_word)
                || is_free_space_or_filler(map_word.to_map())
            {
                NULL_ADDRESS
            } else {
                obj.address()
            };
        }
        // Otherwise, we have a pointer inside a normal page.
        let page = chunk_metadata as *const NormalPage;
        // Try to find the address of a previous valid object on this page.
        let mut base_ptr = MarkingBitmap::find_previous_valid_object(page, maybe_inner_ptr);
        // Iterate through the objects in the page forwards, until we find the object
        // containing maybe_inner_ptr.
        let bitmap = MutablePage::marking_bitmap_const(page as *const MutablePage) as *mut MarkingBitmap;
        loop {
            let obj = HeapObject::from_address(base_ptr);
            let map_word = HeapObject::map_word(obj.arrow(), RELAXED_LOAD);
            if !YoungGenerationConservativeStackVisitor::filter_normal_object(obj, map_word, bitmap) {
                return NULL_ADDRESS;
            }
            let map = map_word.to_map();
            // If the following check ever fails, this most probably means that the page
            // is not iterable and that we have missed some `Heap::make_heap_iterable`
            // before invoking CSS.
            let size = HeapObject::size_from_map(obj.arrow(), map);
            if maybe_inner_ptr < base_ptr.wrapping_add(size as usize) {
                YoungGenerationConservativeStackVisitor::handle_object_found(obj, size as usize, bitmap);
                return if heap_object::is_free_space_or_filler(obj) { NULL_ADDRESS } else { base_ptr };
            }
            base_ptr = base_ptr.wrapping_add(size as usize);
        }
    }

    pub unsafe fn visit_pointer(this: *mut Self, pointer: *const rt::c_void) {
        let address = pointer as *mut rt::c_void as usize;
        V8HeapCompressionSchemeImpl::<MainCage>::process_intermediate_pointers::<
            ConservativeStackVisitorBaseVisitPointerClosure<YoungGenerationConservativeStackVisitor>,
        >(
            address,
            ConservativeStackVisitorBaseVisitPointerClosure::<YoungGenerationConservativeStackVisitor> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl ConservativeStackVisitorBase<ConservativeStackVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackVisitor::destroy(this as *mut StackVisitor); }

    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            cage_base: PtrComprCageBase::from_isolate(isolate),
            code_cage_base: PtrComprCageBase::new(Isolate::code_cage_base(isolate)),
            code_address_region: *Heap::code_region(Isolate::heap(isolate)),
            trusted_cage_base: PtrComprCageBase::new(Isolate::trusted_cage_base(isolate)),
            root_visitor,
            allocator: Heap::memory_allocator(Isolate::heap(isolate)),
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const CONSERVATIVE_STACK_VISITOR_BASE_CONSERVATIVE_STACK_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn visit_pointer(this: *mut Self, pointer: *const rt::c_void) {
        let address = pointer as *mut rt::c_void as usize;
        V8HeapCompressionSchemeImpl::<MainCage>::process_intermediate_pointers::<
            ConservativeStackVisitorBaseVisitPointerClosure<ConservativeStackVisitor>,
        >(
            address,
            ConservativeStackVisitorBaseVisitPointerClosure::<ConservativeStackVisitor> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        ExternalCodeCompressionScheme::process_intermediate_pointers(
            address,
            ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor_2 { this_: this },
        );
        V8HeapCompressionSchemeImpl::<TrustedCage>::process_intermediate_pointers::<
            ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor,
        >(address, ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBase_2<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut ConservativeStackVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut ConservativeStackVisitorBase<ConcreteVisitor>),
    pub visit_pointer: unsafe fn(*mut ConservativeStackVisitorBase<ConcreteVisitor>, *const rt::c_void),
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static CONSERVATIVE_STACK_VISITOR_BASE_MINOR_MS_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBase_2<MinorMSConservativeStackVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorBase_2::<MinorMSConservativeStackVisitor> {
        destroy: ConservativeStackVisitorBase::<MinorMSConservativeStackVisitor>::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorBase::<MinorMSConservativeStackVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointer: ConservativeStackVisitorBase::<MinorMSConservativeStackVisitor>::visit_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static CONSERVATIVE_STACK_VISITOR_BASE_YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBase_2<YoungGenerationConservativeStackVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorBase_2::<YoungGenerationConservativeStackVisitor> {
        destroy: ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointer: ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::visit_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static CONSERVATIVE_STACK_VISITOR_BASE_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeStackVisitorBase_2<ConservativeStackVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeStackVisitorBase_2::<ConservativeStackVisitor> {
        destroy: ConservativeStackVisitorBase::<ConservativeStackVisitor>::destroy,
        delete: |p0| unsafe {
            ConservativeStackVisitorBase::<ConservativeStackVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointer: ConservativeStackVisitorBase::<ConservativeStackVisitor>::visit_pointer,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase<ConservativeStackVisitor>,
}

impl ConservativeStackVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConservativeStackVisitorBase::<Self>::destroy(this as *mut ConservativeStackVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, root_visitor: *mut RootVisitor) -> Self {
        let mut this = Self { base: ConservativeStackVisitorBase::<Self>::new(isolate, root_visitor) };
        this.base.base.vptr = &raw const CONSERVATIVE_STACK_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn filter_page(chunk: *const MemoryChunk) -> bool {
        FlagValues::STICKY_MARK_BITS.to_bool() || !MemoryChunk::is_from_page(chunk)
    }

    #[inline]
    pub unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool { true }

    #[inline]
    pub unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: *mut MarkingBitmap) -> bool { true }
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
    unsafe fn destroy(this: *mut ConservativeStackVisitor) { ConservativeStackVisitor::destroy(this) }
}

pub static CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(rt::VTable<ConservativeStackVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeStackVisitorVtable {
            destroy: ConservativeStackVisitor::destroy,
            delete: |p0| unsafe {
                ConservativeStackVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointer: |p0, p1| unsafe {
                ConservativeStackVisitorBase::<ConservativeStackVisitor>::visit_pointer(
                    p0 as *mut ConservativeStackVisitorBase<ConservativeStackVisitor>,
                    p1,
                )
            },
        },
    },));

pub trait FilterPage: Sized {
    unsafe fn filter_page(chunk: *const MemoryChunk) -> bool;
}

impl FilterPage for ConservativeStackVisitor {
    #[inline(always)]
    unsafe fn filter_page(chunk: *const MemoryChunk) -> bool { ConservativeStackVisitor::filter_page(chunk) }
}

pub trait FilterLargeObject: Sized {
    unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool;
}

impl FilterLargeObject for ConservativeStackVisitor {
    #[inline(always)]
    unsafe fn filter_large_object(p1: TaggedHeapObject, p2: MapWord) -> bool {
        ConservativeStackVisitor::filter_large_object(p1, p2)
    }
}

pub trait FilterNormalObject: Sized {
    unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: *mut MarkingBitmap) -> bool;
}

impl FilterNormalObject for ConservativeStackVisitor {
    #[inline(always)]
    unsafe fn filter_normal_object(p1: TaggedHeapObject, p2: MapWord, p3: *mut MarkingBitmap) -> bool {
        ConservativeStackVisitor::filter_normal_object(p1, p2, p3)
    }
}

impl<ConcreteVisitor: Copy> ConservativeStackVisitorBase<ConcreteVisitor> {
    pub unsafe fn find_base_ptr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize
    where
        ConcreteVisitor: FilterPage + FilterLargeObject + FilterNormalObject,
    {
        // Check if the pointer is contained by a normal or large page owned by this
        // heap. Bail out if it is not.
        // TODO(379788114): Consider introducing a bloom filter for pages.
        let chunk = MemoryAllocator::lookup_chunk_containing_address_in_safepoint((*this).allocator, maybe_inner_ptr);
        if chunk.is_null() {
            return NULL_ADDRESS;
        }
        // This code can run from the shared heap isolate and the slot may point
        // into a client heap isolate, so ignore the isolate check.
        let chunk_metadata = MemoryChunk::metadata_no_isolate_check_const(chunk);
        if !<ConcreteVisitor as FilterPage>::filter_page(chunk) {
            return NULL_ADDRESS;
        }
        // If it is contained in a large page, we want to mark the only object on it.
        if BasePage::is_large(chunk_metadata) {
            // This could be simplified if we could guarantee that there are no free
            // space or filler objects in large pages. A few cctests violate this now.
            let obj = LargePage::get_object(chunk_metadata as *const LargePage);
            let map_word = HeapObject::map_word(obj.arrow(), RELAXED_LOAD);
            return if !<ConcreteVisitor as FilterLargeObject>::filter_large_object(obj, map_word)
                || is_free_space_or_filler(map_word.to_map())
            {
                NULL_ADDRESS
            } else {
                obj.address()
            };
        }
        // Otherwise, we have a pointer inside a normal page.
        let page = chunk_metadata as *const NormalPage;
        // Try to find the address of a previous valid object on this page.
        let mut base_ptr = MarkingBitmap::find_previous_valid_object(page, maybe_inner_ptr);
        // Iterate through the objects in the page forwards, until we find the object
        // containing maybe_inner_ptr.
        let bitmap = MutablePage::marking_bitmap_const(page as *const MutablePage) as *mut MarkingBitmap;
        loop {
            let obj = HeapObject::from_address(base_ptr);
            let map_word = HeapObject::map_word(obj.arrow(), RELAXED_LOAD);
            if !<ConcreteVisitor as FilterNormalObject>::filter_normal_object(obj, map_word, bitmap) {
                return NULL_ADDRESS;
            }
            let map = map_word.to_map();
            // If the following check ever fails, this most probably means that the page
            // is not iterable and that we have missed some `Heap::make_heap_iterable`
            // before invoking CSS.
            let size = HeapObject::size_from_map(obj.arrow(), map);
            if maybe_inner_ptr < base_ptr.wrapping_add(size as usize) {
                return if heap_object::is_free_space_or_filler(obj) { NULL_ADDRESS } else { base_ptr };
            }
            base_ptr = base_ptr.wrapping_add(size as usize);
        }
    }

    pub unsafe fn visit_conservatively_if_pointer(this: *mut Self, address: usize, cage_base: PtrComprCageBase)
    where
        Self: FindBasePtr,
    {
        // Bail out immediately if the pointer is not in the space managed by the
        // allocator.
        if MemoryAllocator::is_outside_allocated_space((*this).allocator, address) {
            return;
        }
        // Proceed with inner-pointer resolution.
        let base_ptr = <Self as FindBasePtr>::find_base_ptr(this, address, cage_base);
        if base_ptr == NULL_ADDRESS {
            return;
        }
        let obj = HeapObject::from_address(base_ptr);
        let mut root = TaggedObject::from_tagged_impl(obj.base);
        ((**((*this).root_visitor as *const *const RootVisitorVtable)).visit_root_pointer)(
            (*this).root_visitor,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_object(
                &raw mut root as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            )),
        );
        // Check that the root visitor did not modify the root slot.
    }
}

pub trait FindBasePtr: Sized {
    unsafe fn find_base_ptr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize;
}

impl FindBasePtr for ConservativeStackVisitorBase<MinorMSConservativeStackVisitor> {
    #[inline(always)]
    unsafe fn find_base_ptr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize {
        ConservativeStackVisitorBase::<MinorMSConservativeStackVisitor>::find_base_ptr(this, maybe_inner_ptr, cage_base)
    }
}

impl FindBasePtr for ConservativeStackVisitorBase<ConservativeStackVisitor> {
    #[inline(always)]
    unsafe fn find_base_ptr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize {
        ConservativeStackVisitorBase::<ConservativeStackVisitor>::find_base_ptr(this, maybe_inner_ptr, cage_base)
    }
}

impl FindBasePtr for ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor> {
    #[inline(always)]
    unsafe fn find_base_ptr(this: *const Self, maybe_inner_ptr: usize, cage_base: PtrComprCageBase) -> usize {
        ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::find_base_ptr_young_generation_conservative_stack_visitor(this, maybe_inner_ptr, cage_base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBaseVisitPointerClosure<ConcreteVisitor> {
    pub this_: *mut ConservativeStackVisitorBase<ConcreteVisitor>,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

impl<ConcreteVisitor: Copy> ConservativeStackVisitorBaseVisitPointerClosure<ConcreteVisitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize)
    where
        ConservativeStackVisitorBase<ConcreteVisitor>: FindBasePtr,
    {
        ConservativeStackVisitorBase::<ConcreteVisitor>::visit_conservatively_if_pointer(
            (*this).this_,
            ptr,
            (*(*this).this_).cage_base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor_2 {
    pub this_: *mut ConservativeStackVisitorBase<ConservativeStackVisitor>,
}

impl ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBase::<ConservativeStackVisitor>::visit_conservatively_if_pointer(
            (*this).this_,
            ptr,
            (*(*this).this_).code_cage_base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor {
    pub this_: *mut ConservativeStackVisitorBase<ConservativeStackVisitor>,
}

impl ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor {
    #[inline]
    pub unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBase::<ConservativeStackVisitor>::visit_conservatively_if_pointer(
            (*this).this_,
            ptr,
            (*(*this).this_).trusted_cage_base,
        );
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, ptr: usize);
}

impl<ConcreteVisitor: Copy> Call for ConservativeStackVisitorBaseVisitPointerClosure<ConcreteVisitor>
where
    ConservativeStackVisitorBase<ConcreteVisitor>: FindBasePtr,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBaseVisitPointerClosure::<ConcreteVisitor>::call(this, ptr)
    }
}

impl Call for ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, ptr: usize) {
        ConservativeStackVisitorBaseVisitPointerClosureConservativeStackVisitor::call(this, ptr)
    }
}
