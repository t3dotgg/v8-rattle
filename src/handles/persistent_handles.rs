// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/persistent-handles.cc, src/handles/persistent-handles.h

use crate::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_usize_ptr;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::{HandleScopeImplementer, kHandleBlockSize};
use crate::src::handles::handles::Handle;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};
use crate::src::utils::detachable_vector::DetachableVector;

impl PersistentHandles {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).blocks_ = vector_usize_ptr::new();
        (*this).block_next_ = std::ptr::null_mut::<usize>();
        (*this).block_limit_ = std::ptr::null_mut::<usize>();
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        PersistentHandlesList::Add(Isolate::persistent_handles_list(isolate), this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        PersistentHandlesList::Remove(Isolate::persistent_handles_list((*this).isolate_), this);
        for block_start in rt::values(
            vector_usize_ptr::begin(&raw mut (*this).blocks_).__i_,
            vector_usize_ptr::end(&raw mut (*this).blocks_).__i_,
        ) {
            internal_DeleteArray_T_63_f1433::<usize>(block_start);
        }
        vector_usize_ptr::__Cr_dtor_6810b(&raw mut (*this).blocks_);
    }

    pub unsafe fn AddBlock(this: *mut Self) {
        let block_start = NewArray::<usize>(kHandleBlockSize as usize);
        vector_usize_ptr::__Cr_push_back_T_7444b(&raw mut (*this).blocks_, block_start);
        (*this).block_next_ = block_start;
        (*this).block_limit_ = block_start.offset(kHandleBlockSize as isize);
    }

    pub unsafe fn GetHandle(this: *mut Self, value: usize) -> *mut usize {
        if (*this).block_next_ == (*this).block_limit_ {
            Self::AddBlock(this);
        }
        *(*this).block_next_ = value;
        let v_1 = (*this).block_next_;
        (*this).block_next_ = v_1.add(1);
        v_1
    }

    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut i: i32 = 0;
        while i < (vector_usize_ptr::size(&raw const (*this).blocks_) as i32).wrapping_sub(1) {
            let block_start = *vector_usize_ptr::op_index(&raw mut (*this).blocks_, i as usize);
            let block_end = block_start.offset(kHandleBlockSize as isize);
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block_start)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block_end)),
            );
            i = i.wrapping_add(1);
        }
        if !vector_usize_ptr::empty(&raw const (*this).blocks_) {
            let block_start = *vector_usize_ptr::back(&raw mut (*this).blocks_);
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block_start)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).block_next_)),
            );
        }
    }
}

impl PersistentHandlesList {
    pub unsafe fn Add(this: *mut Self, persistent_handles: *mut PersistentHandles) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).persistent_handles_mutex_));
        if !(*this).persistent_handles_head_.is_null() {
            (*(*this).persistent_handles_head_).prev_ = persistent_handles;
        }
        (*persistent_handles).prev_ = std::ptr::null_mut::<PersistentHandles>();
        (*persistent_handles).next_ = (*this).persistent_handles_head_;
        (*this).persistent_handles_head_ = persistent_handles;
    }

    pub unsafe fn Remove(this: *mut Self, persistent_handles: *mut PersistentHandles) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"RemovePersistentHandles".as_ptr(),
                __size_: 23,
                _of: std::marker::PhantomData,
            },
        );
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).persistent_handles_mutex_));
        if !(*persistent_handles).next_.is_null() {
            (*(*persistent_handles).next_).prev_ = (*persistent_handles).prev_;
        }
        if !(*persistent_handles).prev_.is_null() {
            (*(*persistent_handles).prev_).next_ = (*persistent_handles).next_;
        } else {
            (*this).persistent_handles_head_ = (*persistent_handles).next_;
        }
    }

    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor, isolate: *mut Isolate) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"IteratePersistentHandles".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
        );
        // Use the lock here because PersistentHandles could be dropped from threads
        // without a LocalHeap.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).persistent_handles_mutex_));
        let mut current = (*this).persistent_handles_head_;
        while !current.is_null() {
            PersistentHandles::Iterate(current, visitor);
            current = (*current).next_;
        }
    }
}

impl PersistentHandlesScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).impl_ = Isolate::handle_scope_implementer(isolate);
        HandleScopeImplementer::BeginPersistentScope((*this).impl_);
        let data = Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer((*this).impl_));
        let new_next = HandleScopeImplementer::GetSpareOrNewBlock((*this).impl_);
        let new_limit = new_next.offset(kHandleBlockSize as isize);
        DetachableVector::<*mut usize>::internal_push_back_T_90881(
            HandleScopeImplementer::blocks((*this).impl_),
            &raw const new_next,
        );
        (*data).level_ = (*data).level_.wrapping_add(1);
        (*this).first_block_ = new_next;
        (*this).prev_limit_ = (*data).limit;
        (*this).prev_next_ = (*data).next;
        (*data).next = new_next;
        (*data).limit = new_limit;
    }

    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = &raw mut (*Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer((*this).impl_))).level_;
        *p_1 = (*p_1).wrapping_sub(1);
    }

    pub unsafe fn Detach(this: *mut Self) -> unique_ptr_PersistentHandles {
        let mut ph = HandleScopeImplementer::DetachPersistent((*this).impl_, (*this).first_block_);
        let _ph = rt::guard(&raw mut ph);
        let data = Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer((*this).impl_));
        (*data).next = (*this).prev_next_;
        (*data).limit = (*this).prev_limit_;
        core::mem::forget(_ph);
        ph
    }

    // static
    pub unsafe fn IsActive(isolate: *mut Isolate) -> bool {
        HandleScopeImplementer::HasPersistentScope(Isolate::handle_scope_implementer(isolate))
    }
}

// PersistentHandles serves as a container for handles that can be passed back
// and forth between threads. Allocation and deallocation of this class is
// thread-safe and the isolate tracks all PersistentHandles containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandles {
    pub isolate_: *mut Isolate,
    pub blocks_: vector_usize_ptr,
    pub block_next_: *mut usize,
    pub block_limit_: *mut usize,
    pub prev_: *mut PersistentHandles,
    pub next_: *mut PersistentHandles,
}

impl PersistentHandles {
    #[inline]
    pub unsafe fn internal_NewHandle_T_36_5a981<T: Copy>(
        this: *mut Self,
        obj: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        Handle::<T>::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn internal_NewHandle_T_36_ba94d<T: Copy>(
        this: *mut Self,
        obj: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        Handle::<T>::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn internal_NewHandle_T_36_2ebd1<T: Copy>(
        this: *mut Self,
        obj: internal_Tagged_351e1<T, Tagged_Object>,
    ) -> Handle<T> {
        Handle::<T>::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_44<T: Copy>(this: *mut Self, obj: Handle<T>) -> Handle<T> {
        Self::internal_NewHandle_T_36_5a981::<T>(this, obj.internal_op_deref_const_a21ff())
    }

    #[inline]
    pub unsafe fn NewHandle_FieldType(
        this: *mut Self,
        obj: internal_Tagged_c3d49<FieldType, Tagged_Object>,
    ) -> Handle<FieldType> {
        Handle::<FieldType>::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_HeapObject(this: *mut Self, obj: Tagged_HeapObject) -> Handle<HeapObject> {
        Handle::<HeapObject>::new_usize_ptr(Self::GetHandle(this, obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Object(this: *mut Self, obj: Tagged_Object) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(Self::GetHandle(this, obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Smi(this: *mut Self, obj: Tagged_Smi) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(Self::GetHandle(this, obj.base.ptr()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesList {
    pub persistent_handles_mutex_: Mutex,
    pub persistent_handles_head_: *mut PersistentHandles,
}

impl PersistentHandlesList {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).persistent_handles_mutex_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).persistent_handles_mutex_);
        (*this).persistent_handles_head_ = std::ptr::null_mut::<PersistentHandles>();
    }
}

// PersistentHandlesScope sets up a scope in which all created main thread
// handles become persistent handles that can be sent to another thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesScope {
    pub first_block_: *mut usize,
    pub prev_limit_: *mut usize,
    pub prev_next_: *mut usize,
    pub impl_: *mut HandleScopeImplementer,
}

impl rt::Destroy for PersistentHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentHandlesScope) { PersistentHandlesScope::dtor(this) }
}
