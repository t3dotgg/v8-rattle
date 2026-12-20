// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr_NativeModule;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::CmpEQImpl_ManagedTypeId_ManagedTypeId;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{CppGCManagedBase, CppGCManagedWrapper, CppGCManaged_NativeModule_Ptr};
use crate::src::objects::tagged::{Tagged_CppGCManagedBase, Tagged_ea67};
use crate::src::sandbox::cppheap_pointer_tag::kCppGCManagedTag;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::wasm::c_api::{FuncData, ManagedData};
use crate::test_::common::copies::include::cppgc::allocation::{MakeGarbageCollected_9935, MakeGarbageCollected_ef17};
use crate::test_::common::copies::lib::__memory::shared_ptr::{shared_ptr_FuncData, shared_ptr_ManagedData};
use crate::test_::common::copies::src::handles::handles::{
    Handle_CppGCManaged_FuncData, Handle_CppGCManaged_ManagedData, handle_CppGCManaged_FuncData,
    handle_CppGCManaged_ManagedData,
};
use crate::test_::common::copies::src::objects::casting::{Cast_7fed, Cast_ac25};
use std::mem::offset_of;

// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_FuncData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_FuncData;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_FuncData::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_ManagedData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_ManagedData;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_ManagedData::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl CppGCManaged_FuncData {
    // static
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_FuncData,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_FuncData {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_FuncData = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_FuncData>()) as *mut shared_ptr_FuncData,
            shared_ptr_FuncData::__Cr_new_shared_ptr_FuncData_ref_0f60c(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_9935(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_FuncData_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_FuncData),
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
        handle_CppGCManaged_FuncData(Cast_7fed(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_ManagedData {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_ManagedData,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_ManagedData {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_ManagedData = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_ManagedData>()) as *mut shared_ptr_ManagedData,
            shared_ptr_ManagedData::new_shared_ptr_ManagedData_ref(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ef17(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_ManagedData_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_ManagedData),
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
        handle_CppGCManaged_ManagedData(Cast_ac25(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_FuncData {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_FuncData_Ptr {
        CppGCManaged_FuncData_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_ManagedData {
    #[inline]
    pub unsafe fn raw(this: *const Self, no_gc: DisallowGarbageCollection) -> *mut ManagedData {
        (*Self::GetSharedPtr(this)).get()
    }
}

impl CppGCManaged_FuncData {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_FuncData {
        shared_ptr_FuncData::__Cr_new_shared_ptr_FuncData_ref_b79a0(*Self::GetSharedPtr(this))
    }

    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_FuncData {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_FuncData::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_FuncData
    }
}

impl CppGCManaged_ManagedData {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_ManagedData {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_ManagedData::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_ManagedData
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_FuncData {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_ManagedData {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_FuncData_Ptr {
    pub ptr_: shared_ptr_FuncData,
}

impl rt::Destroy for CppGCManaged_FuncData_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_FuncData_Ptr) { CppGCManaged_FuncData_Ptr::dtor(this) }
}

impl CppGCManaged_FuncData_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_FuncData::dtor(&raw mut (*this).ptr_); }
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: shared_ptr_NativeModule::new() } }

    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        shared_ptr_NativeModule::__Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(
            &raw mut (*this).ptr_,
            &raw mut (*other).ptr_,
        );
        this
    }
}

impl CppGCManaged_FuncData_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut FuncData { (*this).ptr_.get() }
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    pub unsafe fn internal_as_shared_ptr_35bd6(this: *mut Self) -> shared_ptr_NativeModule {
        shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*this).ptr_)
    }
}

impl CppGCManaged_FuncData_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_FuncData) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_FuncData::__Cr_new_shared_ptr_FuncData_ref_0f60c(&raw mut ptr) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_FuncData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_ManagedData {
    pub _empty: u8,
}

impl TypeIdForManaged_FuncData {
    pub const value: ManagedTypeId = FuncData::kTypeID;
}

pub static TypeIdForManaged_FuncData_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_FuncData::value);

impl TypeIdForManaged_ManagedData {
    pub const value: ManagedTypeId = ManagedData::kTypeID;
}

pub static TypeIdForManaged_ManagedData_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_ManagedData::value);
