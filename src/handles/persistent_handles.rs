// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/persistent-handles.cc, src/handles/persistent-handles.h

use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::{HANDLE_BLOCK_SIZE, HandleScopeImplementer};
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::heap::local_heap::NewHandle;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::utils::allocation::{delete_array, new_array};
use rt::{Place as _, Ptr, Text as _};

/// PersistentHandles serves as a container for handles that can be passed back
/// and forth between threads. Allocation and deallocation of this class is
/// thread-safe and the isolate tracks all PersistentHandles containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandles {
    pub isolate: Ptr<Isolate>,
    pub blocks: vector<Ptr<usize>, allocator<Ptr<usize>>>,
    pub block_next: Ptr<usize>,
    pub block_limit: Ptr<usize>,
    pub prev: Ptr<PersistentHandles>,
    pub next: Ptr<PersistentHandles>,
}

impl PersistentHandles {
    #[inline]
    pub unsafe fn new_handle<T: Copy>(&self, obj: Tagged<T>) -> Handle_2<T> {
        Handle_2::with_location(self.get_handle(obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_union<T: Copy>(&self, obj: TaggedUnion<T>) -> Handle<T> {
        Handle::with_location(self.get_handle(obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_union_2<T: Copy>(&self, obj: TaggedUnion<T, TaggedObject>) -> Handle<T> {
        Handle::with_location(self.get_handle(obj.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_handle<T: Copy>(&self, obj: Handle_2<T>) -> Handle_2<T> { self.new_handle(obj.deref()) }

    #[inline]
    pub unsafe fn new_handle_field_type(&self, obj: Tagged<FieldType, TaggedObject>) -> Handle_2<FieldType> {
        Handle_2::with_location(self.get_handle(obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_heap_object(&self, obj: TaggedHeapObject) -> Handle_2<HeapObject> {
        Handle_2::with_location(self.get_handle(obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_object(&self, obj: TaggedObject) -> Handle<Object> {
        Handle::with_location(self.get_handle(obj.ptr()))
    }

    #[inline]
    pub unsafe fn new_handle_smi(&self, obj: TaggedSmi) -> Handle<Smi> {
        Handle::with_location(self.get_handle(obj.ptr()))
    }
}

impl<T: Copy> NewHandle<Tagged<T>, Handle_2<T>, T> for PersistentHandles {
    #[inline(always)]
    unsafe fn new_handle(&self, obj: Tagged<T>) -> Handle_2<T> { PersistentHandles::new_handle::<T>(self, obj) }
}

rt::forward!(PersistentHandles as NewHandle<Tagged<FieldType, TaggedObject>, Handle_2<FieldType>, FieldType>: new_handle(&self, obj: Tagged<FieldType, TaggedObject>) -> Handle_2<FieldType> = Self::new_handle_field_type);
rt::forward!(PersistentHandles as NewHandle<TaggedHeapObject, Handle_2<HeapObject>, HeapObject>: new_handle(&self, obj: TaggedHeapObject) -> Handle_2<HeapObject> = Self::new_handle_heap_object);
rt::forward!(PersistentHandles as NewHandle<TaggedObject, Handle<Object>, Object>: new_handle(&self, obj: TaggedObject) -> Handle<Object> = Self::new_handle_object);
rt::forward!(PersistentHandles as NewHandle<TaggedSmi, Handle<Smi>, Smi>: new_handle(&self, obj: TaggedSmi) -> Handle<Smi> = Self::new_handle_smi);

impl<T: Copy> NewHandle<TaggedUnion<T>, Handle<T>, T> for PersistentHandles {
    #[inline(always)]
    unsafe fn new_handle(&self, obj: TaggedUnion<T>) -> Handle<T> {
        PersistentHandles::new_handle_union::<T>(self, obj)
    }
}

impl<T: Copy> NewHandle<TaggedUnion<T, TaggedObject>, Handle<T>, T> for PersistentHandles {
    #[inline(always)]
    unsafe fn new_handle(&self, obj: TaggedUnion<T, TaggedObject>) -> Handle<T> {
        PersistentHandles::new_handle_union_2::<T>(self, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesList {
    pub persistent_handles_mutex: Mutex,
    pub persistent_handles_head: Ptr<PersistentHandles>,
}

impl PersistentHandlesList {
    #[inline]
    pub unsafe fn destroy(&self) { self.persistent_handles_mutex.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.persistent_handles_mutex.construct();
        self.m().persistent_handles_head = Ptr::null();
    }
}

/// PersistentHandlesScope sets up a scope in which all created main thread
/// handles become persistent handles that can be sent to another thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesScope {
    pub first_block: Ptr<usize>,
    pub prev_limit: Ptr<usize>,
    pub prev_next: Ptr<usize>,
    pub impl_: Ptr<HandleScopeImplementer>,
}

impl rt::Destroy for PersistentHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentHandlesScope) { PersistentHandlesScope::destroy(&*this) }
}

impl PersistentHandles {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().blocks = vector::<Ptr<usize>, allocator<Ptr<usize>>>::new();
        self.m().block_next = Ptr::null();
        self.m().block_limit = Ptr::null();
        self.m().prev = Ptr::null();
        self.m().next = Ptr::null();
        (*isolate.persistent_handles_list()).add(self.p());
    }

    pub unsafe fn destroy(&self) {
        self.isolate.persistent_handles_list().remove(self.p());
        for block_start in rt::values(self.blocks.begin_mut().__i, self.blocks.end_mut().__i) {
            delete_array(block_start);
        }
        self.blocks.destroy();
    }

    pub unsafe fn add_block(&self) {
        rt::dcheck!(self.block_next == self.block_limit);
        let block_start = new_array::<usize>(HANDLE_BLOCK_SIZE as usize);
        self.blocks.push_back_copy(block_start);
        self.m().block_next = block_start;
        self.m().block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
    }

    pub unsafe fn get_handle(&self, value: usize) -> Ptr<usize> {
        if self.block_next == self.block_limit {
            self.add_block();
        }
        rt::dcheck!(self.block_next < self.block_limit);
        *self.block_next.m() = value;
        let v = self.block_next;
        self.m().block_next = v.add(1);
        v
    }

    pub unsafe fn iterate(&self, visitor: Ptr<RootVisitor>) {
        let mut i: i32 = 0;
        while i < (self.blocks.size() as i32).wrapping_sub(1) {
            let block_start = *self.blocks.index_mut(i as usize);
            let block_end = block_start.offset(HANDLE_BLOCK_SIZE as isize);
            visitor.visit_root_pointers(
                Root::HandleScope,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(block_start),
                FullObjectSlot::with_ptr_ptr(block_end),
            );
            i += 1;
        }
        if !self.blocks.empty() {
            let block_start = *self.blocks.back_mut();
            visitor.visit_root_pointers(
                Root::HandleScope,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(block_start),
                FullObjectSlot::with_ptr_ptr(self.block_next),
            );
        }
    }
}

impl PersistentHandlesList {
    pub unsafe fn add(&self, persistent_handles: Ptr<PersistentHandles>) {
        let _guard = rt::scoped(MutexGuard::new(self.persistent_handles_mutex.p()));
        if !self.persistent_handles_head.is_null() {
            self.persistent_handles_head.m().prev = persistent_handles;
        }
        persistent_handles.m().prev = Ptr::null();
        persistent_handles.m().next = self.persistent_handles_head;
        self.m().persistent_handles_head = persistent_handles;
    }

    pub unsafe fn remove(&self, persistent_handles: Ptr<PersistentHandles>) {
        synchronization_point!(string_view::of(c"RemovePersistentHandles"));
        let _guard = rt::scoped(MutexGuard::new(self.persistent_handles_mutex.p()));
        if !persistent_handles.next.is_null() {
            persistent_handles.next.m().prev = persistent_handles.prev;
        }
        if !persistent_handles.prev.is_null() {
            persistent_handles.prev.m().next = persistent_handles.next;
        } else {
            self.m().persistent_handles_head = persistent_handles.next;
        }
    }

    pub unsafe fn iterate(&self, visitor: Ptr<RootVisitor>, isolate: Ptr<Isolate>) {
        synchronization_point!(string_view::of(c"IteratePersistentHandles"));
        // Use the lock here because PersistentHandles could be dropped from threads
        // without a LocalHeap.
        let _guard = rt::scoped(MutexGuard::new(self.persistent_handles_mutex.p()));
        let mut current = self.persistent_handles_head;
        while !current.is_null() {
            current.iterate(visitor);
            current = current.next;
        }
    }
}

impl PersistentHandlesScope {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().impl_ = isolate.handle_scope_implementer();
        self.impl_.begin_persistent_scope();
        let data = Isolate::from_handle_scope_implementer(self.impl_).handle_scope_data();
        let new_next = self.impl_.get_spare_or_new_block();
        let new_limit = new_next.offset(HANDLE_BLOCK_SIZE as isize);
        self.impl_.blocks().push_back(new_next.p());
        data.m().level_ = data.level_.wrapping_add(1);
        self.m().first_block = new_next;
        self.m().prev_limit = data.limit;
        self.m().prev_next = data.next;
        data.m().next = new_next;
        data.m().limit = new_limit;
    }

    pub unsafe fn destroy(&self) {
        // DCHECK(handles_detached);
        let p = Isolate::from_handle_scope_implementer(self.impl_).handle_scope_data().level_.p();
        *p.m() = (*p).wrapping_sub(1);
        // DCHECK_EQ(Isolate::from_handle_scope_implementer(impl_)->handle_scope_data()->level, prev_level);
    }

    pub unsafe fn detach(&self) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        let mut ph = self.impl_.detach_persistent(self.first_block);
        let _ph = rt::guard(ph.p());
        let data = Isolate::from_handle_scope_implementer(self.impl_).handle_scope_data();
        data.m().next = self.prev_next;
        data.m().limit = self.prev_limit;
        core::mem::forget(_ph);
        ph
    }

    pub unsafe fn is_active(isolate: Ptr<Isolate>) -> bool { isolate.handle_scope_implementer().has_persistent_scope() }
}
