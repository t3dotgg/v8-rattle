// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/local-handles-inl.h, src/handles/local-handles.cc, src/handles/local-handles.h

use std::ptr;
use crate::include::v8_internal::HandleScopeData;
use crate::include::v8_maybe::Dtor;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::builtins::builtins_intl::Deref;
use crate::src::codegen::compiler::New;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::utils::allocation::{delete_array, new_array};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandles {
    pub scope: HandleScopeData,
    pub blocks: vector<*mut usize, allocator<*mut usize>>,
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
        rt::dcheck!(LocalHeap::is_running(local_heap));
        if LocalHeap::is_main_thread(local_heap) {
            return Self::get_main_thread_handle(local_heap, value);
        }
        let handles = LocalHeap::handles(local_heap);
        let mut result = (*handles).scope.next;
        if result == (*handles).scope.limit {
            result = LocalHandles::add_block(handles);
        }
        rt::dcheck!(result < (*handles).scope.limit);
        (*handles).scope.next = (*handles).scope.next.add(1);
        *result = value;
        result
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::construct_from_local_heap(this, LocalIsolate::heap_mut(local_isolate));
    }

    #[inline]
    pub unsafe fn construct_from_local_heap(this: *mut Self, local_heap: *mut LocalHeap) {
        rt::dcheck!(LocalHeap::is_running(local_heap));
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
    pub unsafe fn close_and_escape<T: Copy, U: Copy>(this: *mut Self, handle_value: T) -> T
    where
        T: Deref<U> + New<U, *mut LocalHeap>,
    {
        let value = <T as Deref<U>>::deref(handle_value);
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
        // DCHECK(current->level > current->sealed_level);
        let result = <T as New<U, *mut LocalHeap>>::new(value, (*this).local_heap);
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
        (*this).blocks = vector::new();
        HandleScopeData::initialize(&raw mut (*this).scope);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).scope.limit = ptr::null_mut();
        Self::remove_unused_blocks(this);
        // DCHECK(blocks.empty());
        vector::destroy(&raw mut (*this).blocks);
    }
}

rt::forward!(LocalHandles as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl LocalHandles {
    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut i: i32 = 0;
        while i < (vector::size(&raw const (*this).blocks) as i32).wrapping_sub(1) {
            let block = *vector::index_mut(&raw mut (*this).blocks, i as usize);
            RootVisitor::visit_root_pointers(
                visitor,
                Root::HandleScope,
                ptr::null(),
                FullObjectSlot::with_ptr_ptr(block),
                FullObjectSlot::with_ptr_ptr(block.offset(HANDLE_BLOCK_SIZE as isize)),
            );
            i += 1;
        }
        if !vector::empty(&raw const (*this).blocks) {
            let block = *vector::back_mut(&raw mut (*this).blocks);
            RootVisitor::visit_root_pointers(
                visitor,
                Root::HandleScope,
                ptr::null(),
                FullObjectSlot::with_ptr_ptr(block),
                FullObjectSlot::with_ptr_ptr((*this).scope.next),
            );
        }
    }

    pub unsafe fn add_block(this: *mut Self) -> *mut usize {
        rt::dcheck!((*this).scope.next == (*this).scope.limit);
        let block = new_array::<usize>(HANDLE_BLOCK_SIZE as usize);
        vector::push_back_copy(&raw mut (*this).blocks, block);
        (*this).scope.next = block;
        (*this).scope.limit = block.offset(HANDLE_BLOCK_SIZE as isize);
        block
    }

    pub unsafe fn remove_unused_blocks(this: *mut Self) {
        while !vector::empty(&raw const (*this).blocks) {
            let block_start = *vector::back_mut(&raw mut (*this).blocks);
            let block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
            if block_limit == (*this).scope.limit {
                break;
            }
            vector::pop_back(&raw mut (*this).blocks);
            delete_array(block_start);
        }
    }
}
