// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/local-handles-inl.h, src/handles/local-handles.cc, src/handles/local-handles.h

use crate::include::v8_internal::HandleScopeData;
use crate::lib::__vector::vector::vector_usize_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handle_scope_implementer::kHandleBlockSize;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};

impl LocalHandleScope {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn GetHandle(local_heap: *mut LocalHeap, value: usize) -> *mut usize {
        if LocalHeap::is_main_thread(local_heap) {
            return Self::GetMainThreadHandle(local_heap, value);
        }
        let handles = LocalHeap::handles(local_heap);
        let mut result = (*handles).scope_.next;
        if result == (*handles).scope_.limit {
            result = LocalHandles::AddBlock(handles);
        }
        (*handles).scope_.next = (*handles).scope_.next.add(1);
        *result = value;
        result
    }

    #[inline]
    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::ctor(this, LocalIsolate::heap(local_isolate));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, local_heap: *mut LocalHeap) {
        if LocalHeap::is_main_thread(local_heap) {
            Self::OpenMainThreadScope(this, local_heap);
        } else {
            let handles = LocalHeap::handles(local_heap);
            (*this).local_heap_ = local_heap;
            (*this).prev_next_ = (*handles).scope_.next;
            (*this).prev_limit_ = (*handles).scope_.limit;
            (*handles).scope_.level_ = (*handles).scope_.level_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if LocalHeap::is_main_thread((*this).local_heap_) {
            Self::CloseMainThreadScope((*this).local_heap_, (*this).prev_next_, (*this).prev_limit_);
        } else {
            Self::CloseScope((*this).local_heap_, (*this).prev_next_, (*this).prev_limit_);
        }
    }

    /// TODO(42203211): When direct handles are enabled, the version with
    /// HandleType = DirectHandle does not need to be called, as it simply
    /// closes the scope (which is done by the scope's destructor anyway)
    /// and returns its parameter. This will be cleaned up after direct
    /// handles ship.
    pub unsafe fn CloseAndEscape_ClassBoilerplate_Handle(
        this: *mut Self,
        handle_value: Handle<ClassBoilerplate>,
    ) -> Handle<ClassBoilerplate> {
        let value = handle_value.internal_op_deref_const_a21ff();
        // Throw away all handles in the current scope.
        let current: *mut HandleScopeData;
        if LocalHeap::is_main_thread((*this).local_heap_) {
            current = Isolate::handle_scope_data(Heap::isolate(LocalHeap::heap((*this).local_heap_)));
            Self::CloseMainThreadScope((*this).local_heap_, (*this).prev_next_, (*this).prev_limit_);
        } else {
            current = &raw mut (*LocalHeap::handles((*this).local_heap_)).scope_;
            Self::CloseScope((*this).local_heap_, (*this).prev_next_, (*this).prev_limit_);
        }
        // Allocate one handle in the parent scope.
        let result = Handle::<ClassBoilerplate>::new_T_LocalHeap_ptr(value, (*this).local_heap_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_HeapObject_DirectHandle(
        this: *mut Self,
        handle_value: DirectHandle<HeapObject>,
    ) -> DirectHandle<HeapObject> {
        let value = handle_value.internal_op_deref_const_e170f();
        // Throw away all handles in the current scope.
        let current: *mut HandleScopeData;
        if LocalHeap::is_main_thread((*this).local_heap_) {
            current = Isolate::handle_scope_data(Heap::isolate(LocalHeap::heap((*this).local_heap_)));
            Self::CloseMainThreadScope((*this).local_heap_, (*this).prev_next_, (*this).prev_limit_);
        } else {
            current = &raw mut (*LocalHeap::handles((*this).local_heap_)).scope_;
            Self::CloseScope((*this).local_heap_, (*this).prev_next_, (*this).prev_limit_);
        }
        // Allocate one handle in the parent scope.
        let result = DirectHandle::<HeapObject>::new_Tagged_HeapObject_LocalHeap_ptr(value, (*this).local_heap_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    /// Close the handle scope resetting limits to a previous state.
    #[inline]
    pub unsafe fn CloseScope(local_heap: *mut LocalHeap, prev_next: *mut usize, prev_limit: *mut usize) {
        let handles = LocalHeap::handles(local_heap);
        let mut old_limit = (*handles).scope_.limit;
        (*handles).scope_.next = prev_next;
        (*handles).scope_.limit = prev_limit;
        (*handles).scope_.level_ = (*handles).scope_.level_.wrapping_sub(1);
        if old_limit != (*handles).scope_.limit {
            LocalHandles::RemoveUnusedBlocks(handles);
            old_limit = (*handles).scope_.limit;
        }
    }

    pub unsafe fn GetMainThreadHandle(local_heap: *mut LocalHeap, value: usize) -> *mut usize {
        let isolate = Heap::isolate(LocalHeap::heap(local_heap));
        HandleScope::CreateHandle(isolate, value)
    }

    pub unsafe fn OpenMainThreadScope(this: *mut Self, local_heap: *mut LocalHeap) {
        let isolate = Heap::isolate(LocalHeap::heap(local_heap));
        let data = Isolate::handle_scope_data(isolate);
        (*this).local_heap_ = local_heap;
        (*this).prev_next_ = (*data).next;
        (*this).prev_limit_ = (*data).limit;
        (*data).level_ = (*data).level_.wrapping_add(1);
    }

    pub unsafe fn CloseMainThreadScope(local_heap: *mut LocalHeap, prev_next: *mut usize, prev_limit: *mut usize) {
        let isolate = Heap::isolate(LocalHeap::heap(local_heap));
        HandleScope::CloseScope(isolate, prev_next, prev_limit);
    }
}

impl LocalHandles {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).blocks_ = vector_usize_ptr::new();
        HandleScopeData::Initialize(&raw mut (*this).scope_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).scope_.limit = std::ptr::null_mut::<usize>();
        Self::RemoveUnusedBlocks(this);
        vector_usize_ptr::__Cr_dtor_6810b(&raw mut (*this).blocks_);
    }

    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut i: i32 = 0;
        while i < (vector_usize_ptr::size(&raw const (*this).blocks_) as i32).wrapping_sub(1) {
            let block = *vector_usize_ptr::op_index(&raw mut (*this).blocks_, i as usize);
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block.offset(kHandleBlockSize as isize))),
            );
            i = i.wrapping_add(1);
        }
        if !vector_usize_ptr::empty(&raw const (*this).blocks_) {
            let block = *vector_usize_ptr::back(&raw mut (*this).blocks_);
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).scope_.next)),
            );
        }
    }

    pub unsafe fn AddBlock(this: *mut Self) -> *mut usize {
        let block = NewArray::<usize>(kHandleBlockSize as usize);
        vector_usize_ptr::__Cr_push_back_T_7444b(&raw mut (*this).blocks_, block);
        (*this).scope_.next = block;
        (*this).scope_.limit = block.offset(kHandleBlockSize as isize);
        block
    }

    pub unsafe fn RemoveUnusedBlocks(this: *mut Self) {
        while !vector_usize_ptr::empty(&raw const (*this).blocks_) {
            let block_start = *vector_usize_ptr::back(&raw mut (*this).blocks_);
            let block_limit = block_start.offset(kHandleBlockSize as isize);
            if block_limit == (*this).scope_.limit {
                break;
            }
            vector_usize_ptr::__Cr_pop_back_a6347(&raw mut (*this).blocks_);
            internal_DeleteArray_T_63_f1433::<usize>(block_start);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandles {
    pub scope_: HandleScopeData,
    pub blocks_: vector_usize_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandleScope {
    pub local_heap_: *mut LocalHeap,
    pub prev_limit_: *mut usize,
    pub prev_next_: *mut usize,
}

impl rt::Destroy for LocalHandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHandleScope) { LocalHandleScope::dtor(this) }
}
