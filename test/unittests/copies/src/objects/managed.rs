// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_weak_callback_info::weak_callback_type;
use crate::lib::__memory::shared_ptr::{op_eq_NativeModule, op_eq_NativeModule_NativeModule, shared_ptr_NativeModule};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, IsSharedAllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::Handle_Object;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{
    CppGCManagedBase, CppGCManaged_NativeModule_Ptr, ManagedObjectFinalizer, ManagedPtrDestructor,
};
use crate::src::objects::objects::SharedObjectConditionalSafePublishGuard;
use crate::src::objects::tagged::{Tagged_CppGCManagedBase, Tagged_ea67};
use crate::src::sandbox::cppheap_pointer_tag::kCppGCManagedTag;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::test_::unittests::copies::include::cppgc::allocation::{MakeGarbageCollected_8386, MakeGarbageCollected_eaa7};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    shared_ptr_DeleteCounter, shared_ptr_DeleteNative, shared_ptr_WithSharedManagedTag,
};
use crate::test_::unittests::copies::src::handles::handles::{
    DirectHandle_Managed_WithSharedManagedTag, DirectHandle_TrustedManaged_DeleteCounter,
    Handle_CppGCManaged_DeleteCounter, Handle_CppGCManaged_DeleteNative, handle_CppGCManaged_DeleteCounter,
    handle_CppGCManaged_DeleteNative,
};
use crate::test_::unittests::copies::src::objects::casting::{
    Cast_3b4e, Cast_Object_c7b7, Cast_dd93, Cast_e588, TrustedCast_11d6,
};
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use std::mem::offset_of;

// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_DeleteNative(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_DeleteNative;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_DeleteNative::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_DeleteCounter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_DeleteCounter;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_DeleteCounter::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_WithSharedManagedTag(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_WithSharedManagedTag;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_WithSharedManagedTag::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl Managed_WithSharedManagedTag {
    // static
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_WithSharedManagedTag,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_WithSharedManagedTag {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_WithSharedManagedTag>())
                        as *mut shared_ptr_WithSharedManagedTag,
                    shared_ptr_WithSharedManagedTag::__Cr_new_shared_ptr_WithSharedManagedTag_ref_b8bf5(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_WithSharedManagedTag),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_WithSharedManagedTag::new_Managed_WithSharedManagedTag(Cast_e588(
            Factory::NewForeign_87(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_WithSharedManagedTag(
            GlobalHandles::Create_Managed_WithSharedManagedTag(Isolate::global_handles(isolate), handle.op_deref()),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl TrustedManaged_DeleteCounter {
    // static
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_DeleteCounter,
    ) -> DirectHandle_TrustedManaged_DeleteCounter {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_DeleteCounter>()) as *mut shared_ptr_DeleteCounter,
                    shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_6fd58(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_DeleteCounter),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_TrustedManaged_DeleteCounter::new_TrustedManaged_DeleteCounter(TrustedCast_11d6(
            Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            Cast_Object_c7b7(handle.op_deref(), SourceLocation::CurrentIfDebug()),
        );
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl CppGCManaged_DeleteNative {
    // static
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_DeleteNative,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_DeleteNative {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_DeleteNative = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_DeleteNative>()) as *mut shared_ptr_DeleteNative,
            shared_ptr_DeleteNative::new_shared_ptr_DeleteNative_ref(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_eaa7(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_DeleteNative_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_DeleteNative),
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
        handle_CppGCManaged_DeleteNative(Cast_3b4e(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_DeleteCounter {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_DeleteCounter,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_DeleteCounter {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_DeleteCounter = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_DeleteCounter>()) as *mut shared_ptr_DeleteCounter,
            shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_6fd58(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_8386(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_DeleteCounter_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_DeleteCounter),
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
        handle_CppGCManaged_DeleteCounter(Cast_dd93(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_DeleteNative {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_DeleteCounter {
    pub base: CppGCManagedBase,
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    pub unsafe fn new_Ptr_ref(other: *mut Self) -> Self {
        Self { ptr_: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut (*other).ptr_) }
    }

    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) { shared_ptr_NativeModule::reset(&raw mut (*this).ptr_); }

    #[inline(always)]
    pub unsafe fn op_eq_mutrtcvoid(this: *const Self, p1: *mut rt::c_void) -> bool {
        op_eq_NativeModule((*this).ptr_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, p1: Self) -> bool { op_eq_NativeModule_NativeModule((*this).ptr_, p1.ptr_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_DeleteNative {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_DeleteCounter {
    pub _empty: u8,
}

impl TypeIdForManaged_DeleteNative {
    pub const value: ManagedTypeId = DeleteNative::kTypeID;
}

pub static TypeIdForManaged_DeleteNative_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_DeleteNative::value);

impl TypeIdForManaged_DeleteCounter {
    pub const value: ManagedTypeId = DeleteCounter::kTypeID;
}

pub static TypeIdForManaged_DeleteCounter_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_DeleteCounter::value);

// The use of {Managed<T>} is deprecated. Use {CppGCManaged<T>} instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_WithSharedManagedTag {
    pub base: Foreign,
}

// Exposes the underlying C++ object and keeps the ref counter incremented.
//
// Usage examples:
//
//   managed1.ptr()->DoStuff();  // `Ptr` lives till end of full-expression
//
//   ReadFrom(*managed2.ptr());  // ditto
//
//   Managed<T>::Ptr ptr = managed3.ptr();  // kept for multiple statements
//   ReadFrom(*ptr);
//   WriteTo(ptr.raw());
//
// Note: it's generally unsafe to dereference the raw pointer after the `Ptr`
// went out of scope and GC happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_WithSharedManagedTag_Ptr {
    pub ptr_: shared_ptr_WithSharedManagedTag,
}

impl rt::Destroy for Managed_WithSharedManagedTag_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_WithSharedManagedTag_Ptr) { Managed_WithSharedManagedTag_Ptr::dtor(this) }
}

impl Managed_WithSharedManagedTag_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_WithSharedManagedTag::dtor(&raw mut (*this).ptr_); }

    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut WithSharedManagedTag { (*this).ptr_.get() }

    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_WithSharedManagedTag) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_WithSharedManagedTag::__Cr_new_shared_ptr_WithSharedManagedTag_ref_b8bf5(&raw mut ptr) }
    }
}

impl Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_WithSharedManagedTag_Ptr {
        Managed_WithSharedManagedTag_Ptr::new(
            shared_ptr_WithSharedManagedTag::__Cr_new_shared_ptr_WithSharedManagedTag_ref_81e6c(
                *Self::GetSharedPtrPtr(Self::GetDestructor(this)),
            ),
        )
    }

    // Internally this {Foreign} object stores a pointer to a
    // ManagedPtrDestructor, which again stores the std::shared_ptr.
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_87(this as *const Foreign) as *mut ManagedPtrDestructor
    }

    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_WithSharedManagedTag {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_WithSharedManagedTag
    }
}

// {TrustedManaged<T>} is semantically equivalent to {Managed<T>}, but lives in
// the trusted space. It is thus based on {TrustedForeign} instead of {Foreign}
// and does not need any tagging.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedManaged_DeleteCounter {
    pub base: TrustedForeign,
}

impl TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn raw(this: *const Self, no_gc: DisallowGarbageCollection) -> *mut DeleteCounter {
        (*Self::GetSharedPtrPtr(this)).get()
    }

    #[inline(always)]
    pub unsafe fn unsafe_raw(this: *const Self) -> *mut DeleteCounter { (*Self::GetSharedPtrPtr(this)).get() }

    #[inline(always)]
    pub unsafe fn get(this: *const Self) -> shared_ptr_DeleteCounter {
        shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_b9a83(*Self::GetSharedPtrPtr(this))
    }

    // Internally the {TrustedForeign} stores a pointer to the
    // {std::shared_ptr<CppType>}.
    #[inline]
    pub unsafe fn GetSharedPtrPtr(this: *const Self) -> *mut shared_ptr_DeleteCounter {
        let destructor = TrustedForeign::foreign_address(this as *const TrustedForeign) as *mut ManagedPtrDestructor;
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_DeleteCounter
    }
}
