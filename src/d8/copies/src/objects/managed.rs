// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::CmpEQImpl_ManagedTypeId_ManagedTypeId;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::copies::include::cppgc::allocation::{
    MakeGarbageCollected_69b2, MakeGarbageCollected_871f, MakeGarbageCollected_9b7b,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    op_eq_AsyncHooksWrap, op_eq_Worker, shared_ptr_AsyncHooksWrap, shared_ptr_ModuleEmbedderData, shared_ptr_Worker,
};
use crate::src::d8::copies::src::handles::handles::{
    Handle_CppGCManaged_AsyncHooksWrap, Handle_CppGCManaged_ModuleEmbedderData, Handle_CppGCManaged_Worker,
    handle_CppGCManaged_AsyncHooksWrap, handle_CppGCManaged_ModuleEmbedderData, handle_CppGCManaged_Worker,
};
use crate::src::d8::copies::src::objects::casting::{Cast_2499, Cast_464d, Cast_de51};
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{CppGCManagedBase, CppGCManagedWrapper};
use crate::src::objects::tagged::{Tagged_CppGCManagedBase, Tagged_ea67};
use crate::src::sandbox::cppheap_pointer_tag::kCppGCManagedTag;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use std::mem::offset_of;

// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_ModuleEmbedderData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_ModuleEmbedderData;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_ModuleEmbedderData::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_AsyncHooksWrap(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_AsyncHooksWrap;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_AsyncHooksWrap::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Worker(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_Worker;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_Worker::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl CppGCManaged_ModuleEmbedderData {
    // static
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_ModuleEmbedderData,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_ModuleEmbedderData {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_ModuleEmbedderData = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_ModuleEmbedderData>()) as *mut shared_ptr_ModuleEmbedderData,
            shared_ptr_ModuleEmbedderData::__Cr_new_shared_ptr_ModuleEmbedderData_ref_65e5e(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_871f(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_ModuleEmbedderData_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_ModuleEmbedderData),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_ModuleEmbedderData(Cast_464d(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_AsyncHooksWrap {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_AsyncHooksWrap,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_AsyncHooksWrap {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_AsyncHooksWrap = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_AsyncHooksWrap>()) as *mut shared_ptr_AsyncHooksWrap,
            shared_ptr_AsyncHooksWrap::__Cr_new_shared_ptr_AsyncHooksWrap_ref_6ee0d(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_69b2(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_AsyncHooksWrap_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_AsyncHooksWrap),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_AsyncHooksWrap(Cast_2499(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_Worker {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_Worker,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_Worker {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_Worker = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_Worker>()) as *mut shared_ptr_Worker,
            shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_9b7b(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_Worker_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_Worker),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_Worker(Cast_de51(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_ModuleEmbedderData {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_ModuleEmbedderData_Ptr {
        CppGCManaged_ModuleEmbedderData_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_AsyncHooksWrap {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_AsyncHooksWrap_Ptr {
        CppGCManaged_AsyncHooksWrap_Ptr::new_shared_ptr_AsyncHooksWrap(Self::get(this))
    }
}

impl CppGCManaged_Worker {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_Worker_Ptr {
        CppGCManaged_Worker_Ptr::new_shared_ptr_Worker(Self::get(this))
    }
}

impl CppGCManaged_ModuleEmbedderData {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_ModuleEmbedderData {
        shared_ptr_ModuleEmbedderData::__Cr_new_shared_ptr_ModuleEmbedderData_ref_0c616(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_AsyncHooksWrap {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_AsyncHooksWrap {
        shared_ptr_AsyncHooksWrap::__Cr_new_shared_ptr_AsyncHooksWrap_ref_1a02a(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_Worker {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_Worker {
        shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_ModuleEmbedderData {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_ModuleEmbedderData {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_ModuleEmbedderData::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_ModuleEmbedderData
    }
}

impl CppGCManaged_AsyncHooksWrap {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_AsyncHooksWrap {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_AsyncHooksWrap::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_AsyncHooksWrap
    }
}

impl CppGCManaged_Worker {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_Worker {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_Worker::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_Worker
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_ModuleEmbedderData {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_AsyncHooksWrap {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_Worker {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_ModuleEmbedderData_Ptr {
    pub ptr_: shared_ptr_ModuleEmbedderData,
}

impl rt::Destroy for CppGCManaged_ModuleEmbedderData_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_ModuleEmbedderData_Ptr) {
        CppGCManaged_ModuleEmbedderData_Ptr::dtor(this)
    }
}

impl CppGCManaged_ModuleEmbedderData_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_ModuleEmbedderData::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_AsyncHooksWrap_Ptr {
    pub ptr_: shared_ptr_AsyncHooksWrap,
}

impl rt::Destroy for CppGCManaged_AsyncHooksWrap_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_AsyncHooksWrap_Ptr) { CppGCManaged_AsyncHooksWrap_Ptr::dtor(this) }
}

impl CppGCManaged_AsyncHooksWrap_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_AsyncHooksWrap::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_Worker_Ptr {
    pub ptr_: shared_ptr_Worker,
}

impl rt::Destroy for CppGCManaged_Worker_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_Worker_Ptr) { CppGCManaged_Worker_Ptr::dtor(this) }
}

impl CppGCManaged_Worker_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Worker::dtor(&raw mut (*this).ptr_); }
}

impl CppGCManaged_AsyncHooksWrap_Ptr {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: shared_ptr_AsyncHooksWrap::new() } }
}

impl CppGCManaged_Worker_Ptr {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: shared_ptr_Worker::new() } }

    #[inline(always)]
    pub unsafe fn new_Ptr_ref(other: *mut Self) -> Self {
        Self { ptr_: shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut (*other).ptr_) }
    }
}

impl CppGCManaged_ModuleEmbedderData_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ModuleEmbedderData { (*this).ptr_.get() }
}

impl CppGCManaged_AsyncHooksWrap_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut AsyncHooksWrap { (*this).ptr_.get() }
}

impl CppGCManaged_Worker_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Worker { (*this).ptr_.get() }

    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr_Worker {
        shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut (*this).ptr_)
    }
}

impl CppGCManaged_AsyncHooksWrap_Ptr {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !op_eq_AsyncHooksWrap((*this).ptr_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl CppGCManaged_Worker_Ptr {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool { !op_eq_Worker((*this).ptr_, std::ptr::null_mut::<rt::c_void>()) }
}

impl CppGCManaged_ModuleEmbedderData_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_ModuleEmbedderData) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_ModuleEmbedderData::__Cr_new_shared_ptr_ModuleEmbedderData_ref_65e5e(&raw mut ptr) }
    }
}

impl CppGCManaged_AsyncHooksWrap_Ptr {
    #[inline(always)]
    pub unsafe fn new_shared_ptr_AsyncHooksWrap(mut ptr: shared_ptr_AsyncHooksWrap) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_AsyncHooksWrap::__Cr_new_shared_ptr_AsyncHooksWrap_ref_6ee0d(&raw mut ptr) }
    }
}

impl CppGCManaged_Worker_Ptr {
    #[inline(always)]
    pub unsafe fn new_shared_ptr_Worker(mut ptr: shared_ptr_Worker) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(&raw mut ptr) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_ModuleEmbedderData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_AsyncHooksWrap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_Worker {
    pub _empty: u8,
}

impl TypeIdForManaged_ModuleEmbedderData {
    pub const value: ManagedTypeId = ModuleEmbedderData::kTypeID;
}

pub static TypeIdForManaged_ModuleEmbedderData_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_ModuleEmbedderData::value);

impl TypeIdForManaged_AsyncHooksWrap {
    pub const value: ManagedTypeId = AsyncHooksWrap::kTypeID;
}

pub static TypeIdForManaged_AsyncHooksWrap_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_AsyncHooksWrap::value);

impl TypeIdForManaged_Worker {
    pub const value: ManagedTypeId = Worker::kTypeID;
}

pub static TypeIdForManaged_Worker_value_: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManaged_Worker::value);
