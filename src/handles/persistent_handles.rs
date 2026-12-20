// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/persistent-handles.cc, src/handles/persistent-handles.h

use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{ConstructWithIsolate, ConstructWithIsolate_2, allocator, default_delete, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::{HANDLE_BLOCK_SIZE, HandleScopeImplementer};
use crate::src::handles::handles::Handle;
use crate::src::heap::local_heap::NewHandle;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::detachable_vector::DetachableVector;

/// PersistentHandles serves as a container for handles that can be passed back
/// and forth between threads. Allocation and deallocation of this class is
/// thread-safe and the isolate tracks all PersistentHandles containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandles {
    pub isolate: *mut Isolate,
    pub blocks: vector<*mut usize, allocator<*mut usize>>,
    pub block_next: *mut usize,
    pub block_limit: *mut usize,
    pub prev: *mut PersistentHandles,
    pub next: *mut PersistentHandles,
}

impl PersistentHandles {
    #[inline]
    pub unsafe fn new_handle<T: Copy>(this: *mut Self, obj: Tagged<T>) -> Handle<T> {
        Handle::<T>::with_location(Self::get_handle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_union<T: Copy>(this: *mut Self, obj: TaggedUnion<T>) -> Handle<T> {
        Handle::<T>::with_location(Self::get_handle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_union_2<T: Copy>(this: *mut Self, obj: TaggedUnion<T, TaggedObject>) -> Handle<T> {
        Handle::<T>::with_location(Self::get_handle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_handle<T: Copy>(this: *mut Self, obj: Handle<T>) -> Handle<T> {
        Self::new_handle::<T>(this, obj.deref())
    }

    #[inline]
    pub unsafe fn new_handle_field_type(this: *mut Self, obj: Tagged<FieldType, TaggedObject>) -> Handle<FieldType> {
        Handle::<FieldType>::with_location(Self::get_handle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_heap_object(this: *mut Self, obj: TaggedHeapObject) -> Handle<HeapObject> {
        Handle::<HeapObject>::with_location(Self::get_handle(this, obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_object(this: *mut Self, obj: TaggedObject) -> Handle<Object> {
        Handle::<Object>::with_location(Self::get_handle(this, obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_smi(this: *mut Self, obj: TaggedSmi) -> Handle<Smi> {
        Handle::<Smi>::with_location(Self::get_handle(this, obj.base.ptr()))
    }
}

impl<T: Copy> NewHandle<Tagged<T>, T> for PersistentHandles {
    #[inline(always)]
    unsafe fn new_handle(this: *mut Self, obj: Tagged<T>) -> Handle<T> { PersistentHandles::new_handle::<T>(this, obj) }
}

rt::forward!(PersistentHandles as NewHandle<Tagged<FieldType, TaggedObject>, FieldType>: new_handle(this: *mut Self, obj: Tagged<FieldType, TaggedObject>) -> Handle<FieldType> = Self::new_handle_field_type);
rt::forward!(PersistentHandles as NewHandle<TaggedHeapObject, HeapObject>: new_handle(this: *mut Self, obj: TaggedHeapObject) -> Handle<HeapObject> = Self::new_handle_heap_object);
rt::forward!(PersistentHandles as NewHandle<TaggedObject, Object>: new_handle(this: *mut Self, obj: TaggedObject) -> Handle<Object> = Self::new_handle_object);
rt::forward!(PersistentHandles as NewHandle<TaggedSmi, Smi>: new_handle(this: *mut Self, obj: TaggedSmi) -> Handle<Smi> = Self::new_handle_smi);

impl<T: Copy> NewHandle<TaggedUnion<T>, T> for PersistentHandles {
    #[inline(always)]
    unsafe fn new_handle(this: *mut Self, obj: TaggedUnion<T>) -> Handle<T> {
        PersistentHandles::new_handle_union::<T>(this, obj)
    }
}

impl<T: Copy> NewHandle<TaggedUnion<T, TaggedObject>, T> for PersistentHandles {
    #[inline(always)]
    unsafe fn new_handle(this: *mut Self, obj: TaggedUnion<T, TaggedObject>) -> Handle<T> {
        PersistentHandles::new_handle_union_2::<T>(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesList {
    pub persistent_handles_mutex: Mutex,
    pub persistent_handles_head: *mut PersistentHandles,
}

impl PersistentHandlesList {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutex::destroy(&raw mut (*this).persistent_handles_mutex); }
}

rt::forward!(PersistentHandlesList as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl PersistentHandlesList {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).persistent_handles_mutex);
        (*this).persistent_handles_head = std::ptr::null_mut::<PersistentHandles>();
    }
}

/// PersistentHandlesScope sets up a scope in which all created main thread
/// handles become persistent handles that can be sent to another thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesScope {
    pub first_block: *mut usize,
    pub prev_limit: *mut usize,
    pub prev_next: *mut usize,
    pub impl_: *mut HandleScopeImplementer,
}

impl rt::Destroy for PersistentHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentHandlesScope) { PersistentHandlesScope::destroy(this) }
}

impl PersistentHandles {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).blocks = vector::<*mut usize, allocator<*mut usize>>::new();
        (*this).block_next = std::ptr::null_mut::<usize>();
        (*this).block_limit = std::ptr::null_mut::<usize>();
        (*this).prev = std::ptr::null_mut::<Self>();
        (*this).next = std::ptr::null_mut::<Self>();
        PersistentHandlesList::add(Isolate::persistent_handles_list(isolate), this);
    }
}

rt::forward!(PersistentHandles as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

impl PersistentHandles {
    pub unsafe fn destroy(this: *mut Self) {
        PersistentHandlesList::remove(Isolate::persistent_handles_list((*this).isolate), this);
        for block_start in rt::values(
            vector::<*mut usize, allocator<*mut usize>>::begin_mut(&raw mut (*this).blocks).__i,
            vector::<*mut usize, allocator<*mut usize>>::end_mut(&raw mut (*this).blocks).__i,
        ) {
            delete_array::<usize>(block_start);
        }
        vector::<*mut usize, allocator<*mut usize>>::destroy(&raw mut (*this).blocks);
    }
}

rt::forward!(PersistentHandles as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl PersistentHandles {
    pub unsafe fn add_block(this: *mut Self) {
        let block_start = new_array::<usize>(HANDLE_BLOCK_SIZE as usize);
        vector::<*mut usize, allocator<*mut usize>>::push_back_copy(&raw mut (*this).blocks, block_start);
        (*this).block_next = block_start;
        (*this).block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
    }

    pub unsafe fn get_handle(this: *mut Self, value: usize) -> *mut usize {
        if (*this).block_next == (*this).block_limit {
            Self::add_block(this);
        }
        *(*this).block_next = value;
        let v = (*this).block_next;
        (*this).block_next = v.add(1);
        v
    }

    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut i: i32 = 0;
        while i < (vector::<*mut usize, allocator<*mut usize>>::size(&raw const (*this).blocks) as i32).wrapping_sub(1)
        {
            let block_start =
                *vector::<*mut usize, allocator<*mut usize>>::index_mut(&raw mut (*this).blocks, i as usize);
            let block_end = block_start.offset(HANDLE_BLOCK_SIZE as isize);
            RootVisitor::visit_root_pointers(
                visitor,
                Root::HandleScope,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr_ptr(block_start),
                FullObjectSlot::with_ptr_ptr(block_end),
            );
            i += 1;
        }
        if !vector::<*mut usize, allocator<*mut usize>>::empty(&raw const (*this).blocks) {
            let block_start = *vector::<*mut usize, allocator<*mut usize>>::back_mut(&raw mut (*this).blocks);
            RootVisitor::visit_root_pointers(
                visitor,
                Root::HandleScope,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr_ptr(block_start),
                FullObjectSlot::with_ptr_ptr((*this).block_next),
            );
        }
    }
}

impl PersistentHandlesList {
    pub unsafe fn add(this: *mut Self, persistent_handles: *mut PersistentHandles) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).persistent_handles_mutex));
        if !(*this).persistent_handles_head.is_null() {
            (*(*this).persistent_handles_head).prev = persistent_handles;
        }
        (*persistent_handles).prev = std::ptr::null_mut::<PersistentHandles>();
        (*persistent_handles).next = (*this).persistent_handles_head;
        (*this).persistent_handles_head = persistent_handles;
    }

    pub unsafe fn remove(this: *mut Self, persistent_handles: *mut PersistentHandles) {
        synchronization_point!(string_view::of(c"RemovePersistentHandles"));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).persistent_handles_mutex));
        if !(*persistent_handles).next.is_null() {
            (*(*persistent_handles).next).prev = (*persistent_handles).prev;
        }
        if !(*persistent_handles).prev.is_null() {
            (*(*persistent_handles).prev).next = (*persistent_handles).next;
        } else {
            (*this).persistent_handles_head = (*persistent_handles).next;
        }
    }

    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor, isolate: *mut Isolate) {
        synchronization_point!(string_view::of(c"IteratePersistentHandles"));
        // Use the lock here because PersistentHandles could be dropped from threads
        // without a LocalHeap.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).persistent_handles_mutex));
        let mut current = (*this).persistent_handles_head;
        while !current.is_null() {
            PersistentHandles::iterate(current, visitor);
            current = (*current).next;
        }
    }
}

impl PersistentHandlesScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).impl_ = Isolate::handle_scope_implementer(isolate);
        HandleScopeImplementer::begin_persistent_scope((*this).impl_);
        let data = Isolate::handle_scope_data(Isolate::from_handle_scope_implementer((*this).impl_));
        let new_next = HandleScopeImplementer::get_spare_or_new_block((*this).impl_);
        let new_limit = new_next.offset(HANDLE_BLOCK_SIZE as isize);
        DetachableVector::<*mut usize>::push_back(HandleScopeImplementer::blocks((*this).impl_), &raw const new_next);
        (*data).level_ = (*data).level_.wrapping_add(1);
        (*this).first_block = new_next;
        (*this).prev_limit = (*data).limit;
        (*this).prev_next = (*data).next;
        (*data).next = new_next;
        (*data).limit = new_limit;
    }
}

rt::forward!(PersistentHandlesScope as ConstructWithIsolate_2<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

impl PersistentHandlesScope {
    pub unsafe fn destroy(this: *mut Self) {
        let p = &raw mut (*Isolate::handle_scope_data(Isolate::from_handle_scope_implementer((*this).impl_))).level_;
        *p = (*p).wrapping_sub(1);
    }
}

rt::forward!(PersistentHandlesScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl PersistentHandlesScope {
    pub unsafe fn detach(this: *mut Self) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        let mut ph = HandleScopeImplementer::detach_persistent((*this).impl_, (*this).first_block);
        let _ph = rt::guard(&raw mut ph);
        let data = Isolate::handle_scope_data(Isolate::from_handle_scope_implementer((*this).impl_));
        (*data).next = (*this).prev_next;
        (*data).limit = (*this).prev_limit;
        core::mem::forget(_ph);
        ph
    }

    pub unsafe fn is_active(isolate: *mut Isolate) -> bool {
        HandleScopeImplementer::has_persistent_scope(Isolate::handle_scope_implementer(isolate))
    }
}
