// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/local-handles-inl.h, src/handles/local-handles.cc, src/handles/local-handles.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_internal::HandleScopeData;
use crate::lib::vector::VectorUsizePtrAllocator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable};
use crate::src::utils::allocation::{delete_array, new_array};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandles {
    pub scope: HandleScopeData,
    pub blocks: VectorUsizePtrAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandleScope {
    pub local_heap: *mut LocalHeap,
    pub prev_limit: *mut usize,
    pub prev_next: *mut usize,
}

impl rt::Destroy for LocalHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHandleScope) { LocalHandleScope::destroy(this) }
}

impl LocalHandleScope {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn get_handle(local_heap: *mut LocalHeap, value: usize) -> *mut usize {
        if LocalHeap::is_main_thread(local_heap) {
            return Self::get_main_thread_handle(local_heap, value);
        }
        let handles = LocalHeap::handles(local_heap);
        let mut result = (*handles).scope.next;
        if result == (*handles).scope.limit {
            result = LocalHandles::add_block(handles);
        }
        (*handles).scope.next = (*handles).scope.next.add(1);
        *result = value;
        result
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::construct_from_local_heap(this, LocalIsolate::heap(local_isolate));
    }

    #[inline]
    pub unsafe fn construct_from_local_heap(this: *mut Self, local_heap: *mut LocalHeap) {
        if LocalHeap::is_main_thread(local_heap) {
            Self::open_main_thread_scope(this, local_heap);
        } else {
            let handles = LocalHeap::handles(local_heap);
            (*this).local_heap = local_heap;
            (*this).prev_next = (*handles).scope.next;
            (*this).prev_limit = (*handles).scope.limit;
            (*handles).scope.level_ = (*handles).scope.level_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if LocalHeap::is_main_thread((*this).local_heap) {
            Self::close_main_thread_scope((*this).local_heap, (*this).prev_next, (*this).prev_limit);
        } else {
            Self::close_scope((*this).local_heap, (*this).prev_next, (*this).prev_limit);
        }
    }

    /// TODO(42203211): When direct handles are enabled, the version with
    /// HandleType = DirectHandle does not need to be called, as it simply
    /// closes the scope (which is done by the scope's destructor anyway)
    /// and returns its parameter. This will be cleaned up after direct
    /// handles ship.
    pub unsafe fn close_and_escape_class_boilerplate(
        this: *mut Self,
        handle_value: Handle<ClassBoilerplate>,
    ) -> Handle<ClassBoilerplate> {
        let value = handle_value.deref();
        // Throw away all handles in the current scope.
        let current: *mut HandleScopeData;
        if LocalHeap::is_main_thread((*this).local_heap) {
            current = Isolate::handle_scope_data(Heap::isolate(LocalHeap::heap((*this).local_heap)));
            Self::close_main_thread_scope((*this).local_heap, (*this).prev_next, (*this).prev_limit);
        } else {
            current = &raw mut (*LocalHeap::handles((*this).local_heap)).scope;
            Self::close_scope((*this).local_heap, (*this).prev_next, (*this).prev_limit);
        }
        // Allocate one handle in the parent scope.
        let result = Handle::<ClassBoilerplate>::with_object_and_local_heap(value, (*this).local_heap);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_heap_object(
        this: *mut Self,
        handle_value: DirectHandle<HeapObject>,
    ) -> DirectHandle<HeapObject> {
        let value = handle_value.deref_heap_object();
        // Throw away all handles in the current scope.
        let current: *mut HandleScopeData;
        if LocalHeap::is_main_thread((*this).local_heap) {
            current = Isolate::handle_scope_data(Heap::isolate(LocalHeap::heap((*this).local_heap)));
            Self::close_main_thread_scope((*this).local_heap, (*this).prev_next, (*this).prev_limit);
        } else {
            current = &raw mut (*LocalHeap::handles((*this).local_heap)).scope;
            Self::close_scope((*this).local_heap, (*this).prev_next, (*this).prev_limit);
        }
        // Allocate one handle in the parent scope.
        let result =
            DirectHandle::<HeapObject>::with_object_and_local_heap::<TaggedHeapObject>(value, (*this).local_heap);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next = (*current).next;
        (*this).prev_limit = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    /// Close the handle scope resetting limits to a previous state.
    #[inline]
    pub unsafe fn close_scope(local_heap: *mut LocalHeap, prev_next: *mut usize, prev_limit: *mut usize) {
        let handles = LocalHeap::handles(local_heap);
        let mut old_limit = (*handles).scope.limit;
        (*handles).scope.next = prev_next;
        (*handles).scope.limit = prev_limit;
        (*handles).scope.level_ = (*handles).scope.level_.wrapping_sub(1);
        if old_limit != (*handles).scope.limit {
            LocalHandles::remove_unused_blocks(handles);
            old_limit = (*handles).scope.limit;
        }
    }

    pub unsafe fn get_main_thread_handle(local_heap: *mut LocalHeap, value: usize) -> *mut usize {
        let isolate = Heap::isolate(LocalHeap::heap(local_heap));
        HandleScope::create_handle(isolate, value)
    }

    pub unsafe fn open_main_thread_scope(this: *mut Self, local_heap: *mut LocalHeap) {
        let isolate = Heap::isolate(LocalHeap::heap(local_heap));
        let data = Isolate::handle_scope_data(isolate);
        (*this).local_heap = local_heap;
        (*this).prev_next = (*data).next;
        (*this).prev_limit = (*data).limit;
        (*data).level_ = (*data).level_.wrapping_add(1);
    }

    pub unsafe fn close_main_thread_scope(local_heap: *mut LocalHeap, prev_next: *mut usize, prev_limit: *mut usize) {
        let isolate = Heap::isolate(LocalHeap::heap(local_heap));
        HandleScope::close_scope(isolate, prev_next, prev_limit);
    }
}

impl LocalHandles {
    pub unsafe fn construct(this: *mut Self) {
        (*this).blocks = VectorUsizePtrAllocator::new();
        HandleScopeData::initialize(&raw mut (*this).scope);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).scope.limit = std::ptr::null_mut::<usize>();
        Self::remove_unused_blocks(this);
        VectorUsizePtrAllocator::destroy(&raw mut (*this).blocks);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for LocalHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LocalHandles::destroy(this) }
}

impl LocalHandles {
    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut i: i32 = 0;
        while i < (VectorUsizePtrAllocator::size(&raw const (*this).blocks) as i32).wrapping_sub(1) {
            let block = *VectorUsizePtrAllocator::index(&raw mut (*this).blocks, i as usize);
            ((**(visitor as *const *const RootVisitorVtable)).visit_root_pointers)(
                visitor,
                Root::HandleScope as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::with_ptr_ptr(block)),
                rt::same_bytes(FullObjectSlot::with_ptr_ptr(block.offset(HANDLE_BLOCK_SIZE as isize))),
            );
            i += 1;
        }
        if !VectorUsizePtrAllocator::empty(&raw const (*this).blocks) {
            let block = *VectorUsizePtrAllocator::back(&raw mut (*this).blocks);
            ((**(visitor as *const *const RootVisitorVtable)).visit_root_pointers)(
                visitor,
                Root::HandleScope as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::with_ptr_ptr(block)),
                rt::same_bytes(FullObjectSlot::with_ptr_ptr((*this).scope.next)),
            );
        }
    }

    pub unsafe fn add_block(this: *mut Self) -> *mut usize {
        let block = new_array::<usize>(HANDLE_BLOCK_SIZE as usize);
        VectorUsizePtrAllocator::push_back(&raw mut (*this).blocks, block);
        (*this).scope.next = block;
        (*this).scope.limit = block.offset(HANDLE_BLOCK_SIZE as isize);
        block
    }

    pub unsafe fn remove_unused_blocks(this: *mut Self) {
        while !VectorUsizePtrAllocator::empty(&raw const (*this).blocks) {
            let block_start = *VectorUsizePtrAllocator::back(&raw mut (*this).blocks);
            let block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
            if block_limit == (*this).scope.limit {
                break;
            }
            VectorUsizePtrAllocator::pop_back(&raw mut (*this).blocks);
            delete_array::<usize>(block_start);
        }
    }
}
