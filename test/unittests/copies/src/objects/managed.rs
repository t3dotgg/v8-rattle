// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::v8_isolate;
use crate::include::cppgc::allocation::make_garbage_collected_fn;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_weak_callback_info::WeakCallbackType;
use crate::lib::memory::{eq_shared_ptr, eq_x, shared_ptr};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, is_shared_allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::{
    CppGCManaged, CppGCManagedBase, CppGCManagedPtr, Managed, ManagedPtrDestructor, TrustedManaged, TypeIdForManaged,
    managed_object_finalizer,
};
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionCppHeapExternalObject;
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use rt::offset_of;

impl CppGCManagedPtr<NativeModule> {
    #[inline(always)]
    pub unsafe fn reset(this: *mut Self) { <shared_ptr<NativeModule>>::reset(&raw mut (*this).ptr); }

    #[inline(always)]
    pub unsafe fn eq(this: *const Self, p1: *mut rt::c_void) -> bool {
        eq_x::<NativeModule>((*this).ptr, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline(always)]
    pub unsafe fn eq_cpp_gc_managed_ptr(this: *const Self, p1: Self) -> bool {
        eq_shared_ptr::<NativeModule>((*this).ptr, p1.ptr)
    }
}

impl TypeIdForManaged<DeleteNative> {
    pub const VALUE: ManagedTypeId = DeleteNative::TYPE_ID;
}

pub static VALUE_DELETE_NATIVE_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<DeleteNative>::VALUE);

impl TypeIdForManaged<DeleteCounter> {
    pub const VALUE: ManagedTypeId = DeleteCounter::TYPE_ID;
}

pub static VALUE_DELETE_COUNTER_STATIC: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<DeleteCounter>::VALUE);

impl TrustedManaged<DeleteCounter> {
    /// Get a copy of the shared pointer to the C++ object.
    #[inline(always)]
    pub unsafe fn get(this: *const Self) -> shared_ptr<DeleteCounter> {
        <shared_ptr<DeleteCounter>>::new_copy(*Self::get_shared_ptr_ptr(this))
    }

    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn from(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteCounter>,
    ) -> DirectHandle<TrustedManaged<DeleteCounter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DeleteCounter>>()) as *mut shared_ptr<DeleteCounter>,
                    <shared_ptr<DeleteCounter>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_delete_counter),
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            isolate as *mut v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<DeleteCounter>>::from_handle(trusted_cast::<
            Handle<TrustedForeign>,
            Handle<TrustedManaged<DeleteCounter>>,
            TrustedManaged<DeleteCounter>,
            TrustedForeign,
        >(
            Factory::new_trusted_foreign(Isolate::factory(isolate), destructor as usize),
        ));
        let global_handle = GlobalHandles::create_object(
            Isolate::global_handles(isolate),
            cast::<Tagged<TrustedManaged<DeleteCounter>>, TaggedObject, Object, TrustedManaged<DeleteCounter>>(
                handle.deref(),
            ),
        );
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

// Include the non-inl header before the rest of the headers.

/// Called by either isolate shutdown or the {managed_object_finalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn destructor_delete_native(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DeleteNative>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<DeleteNative>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn destructor_delete_counter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DeleteCounter>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<DeleteCounter>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn destructor_with_shared_managed_tag(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<WithSharedManagedTag>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<WithSharedManagedTag>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl Managed<WithSharedManagedTag> {
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn from(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WithSharedManagedTag>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<WithSharedManagedTag>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::from_move(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WithSharedManagedTag>>())
                        as *mut shared_ptr<WithSharedManagedTag>,
                    <shared_ptr<WithSharedManagedTag>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_with_shared_managed_tag),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<WithSharedManagedTag>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<WithSharedManagedTag>>,
            Managed<WithSharedManagedTag>,
            Foreign,
        >(Factory::new_foreign::<87>(
            Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle::<Managed<WithSharedManagedTag>>(GlobalHandles::create::<
            Managed<WithSharedManagedTag>,
        >(
            Isolate::global_handles(isolate),
            handle.deref(),
        ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer),
            WeakCallbackType::Parameter,
        );
        Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl CppGCManaged<DeleteNative> {
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteNative>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<DeleteNative>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DeleteNative>>()) as *mut shared_ptr<DeleteNative>,
            <shared_ptr<DeleteNative>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<DeleteNative>(
            CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(isolate as *const v8_isolate::Isolate)),
            VALUE_DELETE_NATIVE_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_delete_native),
            &mut (isolate as *mut v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<DeleteNative>>, CppGCManaged<DeleteNative>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<DeleteNative>>,
                CppGCManaged<DeleteNative>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<DeleteCounter> {
    pub unsafe fn create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteCounter>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<DeleteCounter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DeleteCounter>>()) as *mut shared_ptr<DeleteCounter>,
            <shared_ptr<DeleteCounter>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<DeleteCounter>(
            CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(isolate as *const v8_isolate::Isolate)),
            VALUE_DELETE_COUNTER_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_delete_counter),
            &mut (isolate as *mut v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppHeapExternalObject>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<DeleteCounter>>, CppGCManaged<DeleteCounter>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<DeleteCounter>>,
                CppGCManaged<DeleteCounter>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}
