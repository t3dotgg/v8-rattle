// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::cppgc::allocation::MakeGarbageCollected_ManagedTypeId_ref;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_weak_callback_info::weak_callback_type;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, op_eq, shared_ptr};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, IsSharedAllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_aeb07, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_TrustedCast_T_SourceLocation_390_77a4d,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{
    CppGCManaged, CppGCManagedBase, CppGCManaged_Ptr, Managed, ManagedObjectFinalizer, ManagedPtrDestructor,
    TrustedManaged, TypeIdForManaged,
};
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::sandbox::cppheap_pointer_tag::kCppGCManagedTag;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use rt::offset_of;

// Include the non-inl header before the rest of the headers.

/// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_DeleteNative(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DeleteNative, *mut DeleteNative>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<DeleteNative, *mut DeleteNative>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_DeleteCounter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DeleteCounter, *mut DeleteCounter>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<DeleteCounter, *mut DeleteCounter>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_WithSharedManagedTag(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<WithSharedManagedTag, *mut WithSharedManagedTag>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<WithSharedManagedTag, *mut WithSharedManagedTag>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl Managed<WithSharedManagedTag> {
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn From_shared_ptr_WithSharedManagedTag(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WithSharedManagedTag, *mut WithSharedManagedTag>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<WithSharedManagedTag>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WithSharedManagedTag, *mut WithSharedManagedTag>>())
                        as *mut shared_ptr<WithSharedManagedTag, *mut WithSharedManagedTag>,
                    shared_ptr::<WithSharedManagedTag, *mut WithSharedManagedTag>::__Cr_new_T_8c1f9(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_WithSharedManagedTag),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<WithSharedManagedTag>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<WithSharedManagedTag>>(
                Factory::NewForeign::<87>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle =
            Handle::<Object>::new_T_172::<Managed<WithSharedManagedTag>>(GlobalHandles::internal_Create_T_19_50ebd::<
                Managed<WithSharedManagedTag>,
            >(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl TrustedManaged<DeleteCounter> {
    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn From_shared_ptr_DeleteCounter(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteCounter, *mut DeleteCounter>,
    ) -> DirectHandle<TrustedManaged<DeleteCounter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DeleteCounter, *mut DeleteCounter>>())
                        as *mut shared_ptr<DeleteCounter, *mut DeleteCounter>,
                    shared_ptr::<DeleteCounter, *mut DeleteCounter>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_DeleteCounter),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<DeleteCounter>>::internal_new_T_674_f08ef(
            internal_TrustedCast_T_SourceLocation_390_77a4d::<TrustedForeign, TrustedManaged<DeleteCounter>>(
                Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            internal_Cast_T_SourceLocation_520_aeb07::<TrustedManaged<DeleteCounter>>(
                handle.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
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

    /// Get a copy of the shared pointer to the C++ object.
    #[inline(always)]
    pub unsafe fn get(this: *const Self) -> shared_ptr<DeleteCounter, *mut DeleteCounter> {
        shared_ptr::<DeleteCounter, *mut DeleteCounter>::__Cr_new_T_d58d3(*Self::GetSharedPtrPtr(this))
    }
}

impl CppGCManaged<DeleteNative> {
    pub unsafe fn Create_shared_ptr_DeleteNative(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteNative, *mut DeleteNative>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<DeleteNative>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DeleteNative, *mut DeleteNative>>())
                as *mut shared_ptr<DeleteNative, *mut DeleteNative>,
            shared_ptr::<DeleteNative, *mut DeleteNative>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<DeleteNative>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<DeleteNative>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<DeleteNative>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<DeleteCounter> {
    pub unsafe fn Create_shared_ptr_DeleteCounter(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteCounter, *mut DeleteCounter>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<DeleteCounter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DeleteCounter, *mut DeleteCounter>>())
                as *mut shared_ptr<DeleteCounter, *mut DeleteCounter>,
            shared_ptr::<DeleteCounter, *mut DeleteCounter>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<DeleteCounter>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<DeleteCounter>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<DeleteCounter>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged_Ptr<NativeModule> {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        shared_ptr::<NativeModule, *mut NativeModule>::reset(&raw mut (*this).ptr_);
    }

    #[inline(always)]
    pub unsafe fn op_eq_mutrtcvoid(this: *const Self, p1: *mut rt::c_void) -> bool {
        __Cr_op_eq_T_mutrtcvoid_1005_5d793::<NativeModule>((*this).ptr_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, p1: Self) -> bool { op_eq::<NativeModule>((*this).ptr_, p1.ptr_) }
}

impl TypeIdForManaged<DeleteNative> {
    pub const internal_value_73cfd: ManagedTypeId = DeleteNative::kTypeID;
}

pub static TypeIdForManaged_DeleteNative_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<DeleteNative>::internal_value_73cfd);

impl TypeIdForManaged<DeleteCounter> {
    pub const internal_value_b6ab0: ManagedTypeId = DeleteCounter::kTypeID;
}

pub static TypeIdForManaged_DeleteCounter_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<DeleteCounter>::internal_value_b6ab0);
