// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/local-handles-inl.h, src/handles/local-handles.cc, src/handles/local-handles.h

use crate::include::v8_internal::HandleScopeData;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::utils::allocation::{delete_array, new_array};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandles {
    pub scope: HandleScopeData,
    pub blocks: vector<Ptr<usize>, allocator<Ptr<usize>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandleScope {
    pub local_heap: Ptr<LocalHeap>,
    pub prev_limit: Ptr<usize>,
    pub prev_next: Ptr<usize>,
}

impl rt::Destroy for LocalHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHandleScope) { LocalHandleScope::destroy(&*this) }
}

impl LocalHandleScope {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn get_handle(local_heap: Ptr<LocalHeap>, value: usize) -> Ptr<usize> {
        rt::dcheck!(local_heap.is_running());
        if local_heap.is_main_thread() {
            return Self::get_main_thread_handle(local_heap, value);
        }
        let handles = local_heap.handles();
        let mut result = handles.scope.next;
        if result == handles.scope.limit {
            result = handles.add_block();
        }
        rt::dcheck!(result < handles.scope.limit);
        handles.m().scope.next = handles.scope.next.add(1);
        *result.m() = value;
        result
    }

    #[inline]
    pub unsafe fn construct(&self, local_isolate: Ptr<LocalIsolate>) {
        self.construct_from_local_heap(local_isolate.heap_mut());
    }

    #[inline]
    pub unsafe fn construct_from_local_heap(&self, local_heap: Ptr<LocalHeap>) {
        rt::dcheck!(local_heap.is_running());
        if local_heap.is_main_thread() {
            self.open_main_thread_scope(local_heap);
        } else {
            let handles = local_heap.handles();
            self.m().local_heap = local_heap;
            self.m().prev_next = handles.scope.next;
            self.m().prev_limit = handles.scope.limit;
            handles.m().scope.level_ = handles.scope.level_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.local_heap.is_main_thread() {
            Self::close_main_thread_scope(self.local_heap, self.prev_next, self.prev_limit);
        } else {
            Self::close_scope(self.local_heap, self.prev_next, self.prev_limit);
        }
    }

    /// TODO(42203211): When direct handles are enabled, the version with
    /// HandleType = DirectHandle does not need to be called, as it simply
    /// closes the scope (which is done by the scope's destructor anyway)
    /// and returns its parameter. This will be cleaned up after direct
    /// handles ship.
    pub unsafe fn close_and_escape_class_boilerplate(
        &self,
        handle_value: Handle_2<ClassBoilerplate>,
    ) -> Handle_2<ClassBoilerplate> {
        let value = handle_value.deref();
        // Throw away all handles in the current scope.
        let current: Ptr<HandleScopeData>;
        if self.local_heap.is_main_thread() {
            current = self.local_heap.heap().isolate().handle_scope_data();
            Self::close_main_thread_scope(self.local_heap, self.prev_next, self.prev_limit);
        } else {
            current = self.local_heap.handles().scope.p();
            Self::close_scope(self.local_heap, self.prev_next, self.prev_limit);
        }
        // Allocate one handle in the parent scope.
        // DCHECK(current->level > current->sealed_level);
        let result = Handle_2::with_object_and_local_heap(value, self.local_heap);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        self.m().prev_next = current.next;
        self.m().prev_limit = current.limit;
        current.m().level_ = current.level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_heap_object(
        &self,
        handle_value: DirectHandle<HeapObject>,
    ) -> DirectHandle<HeapObject> {
        let value = handle_value.deref_heap_object();
        // Throw away all handles in the current scope.
        let current: Ptr<HandleScopeData>;
        if self.local_heap.is_main_thread() {
            current = self.local_heap.heap().isolate().handle_scope_data();
            Self::close_main_thread_scope(self.local_heap, self.prev_next, self.prev_limit);
        } else {
            current = self.local_heap.handles().scope.p();
            Self::close_scope(self.local_heap, self.prev_next, self.prev_limit);
        }
        // Allocate one handle in the parent scope.
        // DCHECK(current->level > current->sealed_level);
        let result = <DirectHandle<HeapObject>>::with_object_and_local_heap(value, self.local_heap);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        self.m().prev_next = current.next;
        self.m().prev_limit = current.limit;
        current.m().level_ = current.level_.wrapping_add(1);
        result
    }

    /// Close the handle scope resetting limits to a previous state.
    #[inline]
    pub unsafe fn close_scope(local_heap: Ptr<LocalHeap>, prev_next: Ptr<usize>, prev_limit: Ptr<usize>) {
        let handles = local_heap.handles();
        let mut old_limit = handles.scope.limit;
        handles.m().scope.next = prev_next;
        handles.m().scope.limit = prev_limit;
        handles.m().scope.level_ = handles.scope.level_.wrapping_sub(1);
        if old_limit != handles.scope.limit {
            handles.remove_unused_blocks();
            old_limit = handles.scope.limit;
        }
    }

    pub unsafe fn get_main_thread_handle(local_heap: Ptr<LocalHeap>, value: usize) -> Ptr<usize> {
        let isolate = local_heap.heap().isolate();
        HandleScope::create_handle(isolate, value)
    }

    pub unsafe fn open_main_thread_scope(&self, local_heap: Ptr<LocalHeap>) {
        let isolate = local_heap.heap().isolate();
        let data = isolate.handle_scope_data();
        self.m().local_heap = local_heap;
        self.m().prev_next = data.next;
        self.m().prev_limit = data.limit;
        data.m().level_ = data.level_.wrapping_add(1);
    }

    pub unsafe fn close_main_thread_scope(local_heap: Ptr<LocalHeap>, prev_next: Ptr<usize>, prev_limit: Ptr<usize>) {
        let isolate = local_heap.heap().isolate();
        HandleScope::close_scope(isolate, prev_next, prev_limit);
    }
}

impl LocalHandles {
    pub unsafe fn construct(&self) {
        self.m().blocks = vector::<Ptr<usize>, allocator<Ptr<usize>>>::new();
        self.scope.initialize();
    }

    pub unsafe fn destroy(&self) {
        self.m().scope.limit = Ptr::null();
        self.remove_unused_blocks();
        // DCHECK(blocks.empty());
        self.blocks.destroy();
    }

    pub unsafe fn iterate(&self, visitor: Ptr<RootVisitor>) {
        let mut i: i32 = 0;
        while i < (self.blocks.size() as i32).wrapping_sub(1) {
            let block = *self.blocks.index_mut(i as usize);
            visitor.visit_root_pointers(
                Root::HandleScope,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(block),
                FullObjectSlot::with_ptr_ptr(block.offset(HANDLE_BLOCK_SIZE as isize)),
            );
            i += 1;
        }
        if !self.blocks.empty() {
            let block = *self.blocks.back_mut();
            visitor.visit_root_pointers(
                Root::HandleScope,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(block),
                FullObjectSlot::with_ptr_ptr(self.scope.next),
            );
        }
    }

    pub unsafe fn add_block(&self) -> Ptr<usize> {
        rt::dcheck!(self.scope.next == self.scope.limit);
        let block = new_array::<usize>(HANDLE_BLOCK_SIZE as usize);
        self.blocks.push_back_copy(block);
        self.m().scope.next = block;
        self.m().scope.limit = block.offset(HANDLE_BLOCK_SIZE as isize);
        block
    }

    pub unsafe fn remove_unused_blocks(&self) {
        while !self.blocks.empty() {
            let block_start = *self.blocks.back_mut();
            let block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
            if block_limit == self.scope.limit {
                break;
            }
            self.blocks.pop_back();
            delete_array(block_start);
        }
    }
}
