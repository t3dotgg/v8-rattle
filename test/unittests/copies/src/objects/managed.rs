// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.h

use crate::include::v8_isolate;
use crate::include::cppgc::allocation::make_garbage_collected_shared_ptr;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::{ManagedTypeId, WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG};
use crate::include::v8_weak_callback_info::WeakCallbackType;
use crate::lib::memory::{eq_value, eq_value_ptrrtcvoid, shared_ptr};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::{AllocationType, is_shared_allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandleDeleteCounter, DirectHandleWithSharedManagedTag, Handle, Handle_2, handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::managed::{
    CppGCManaged, CppGCManagedBase, CppGCManagedPtr, Managed, ManagedPtrDestructor, TrustedManaged, TypeIdForManaged,
    destructor, managed_object_finalizer_plain,
};
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::sandbox::cppheap_pointer_tag::CPP_GC_MANAGED_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl CppGCManagedPtr<NativeModule> {
    #[inline(always)]
    pub unsafe fn reset(&self) { self.ptr.reset(); }

    #[inline(always)]
    pub unsafe fn eq(&self, p1: Ptr<rt::c_void>) -> bool { eq_value_ptrrtcvoid(self.ptr, Ptr::null()) }

    #[inline(always)]
    pub unsafe fn eq_cpp_gc_managed_ptr(&self, other: Self) -> bool { eq_value(self.ptr, other.ptr) }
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
    pub unsafe fn get(&self) -> shared_ptr<DeleteCounter> { shared_ptr::new_copy(*self.get_shared_ptr_ptr()) }

    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteCounter>,
    ) -> DirectHandleDeleteCounter {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DeleteCounter>>()).cast::<shared_ptr<DeleteCounter>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_delete_counter),
                SharedFlag::new(false),
            ),
        );
        destructor.base.p().cast::<ExternalMemoryAccounter>().increase(isolate.cast(), estimated_size);
        let handle = DirectHandleDeleteCounter::from_handle(trusted_cast::<
            TrustedManaged<DeleteCounter>,
            TrustedForeign,
            _,
            Handle_2<TrustedManaged<DeleteCounter>>,
        >(
            isolate.factory().new_trusted_foreign(destructor.raw() as usize),
        ));
        let global_handle =
            isolate.global_handles().create_object(cast::<Object, TrustedManaged<DeleteCounter>, _, _>(handle.deref()));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

pub unsafe fn destructor_plain_delete_native(p0: *mut rt::c_void) { destructor::<DeleteNative>(Ptr::new(p0)) }

pub unsafe fn destructor_plain_delete_counter(p0: *mut rt::c_void) { destructor::<DeleteCounter>(Ptr::new(p0)) }

pub unsafe fn destructor_plain_with_shared_managed_tag(p0: *mut rt::c_void) {
    destructor::<WithSharedManagedTag>(Ptr::new(p0))
}

impl Managed<WithSharedManagedTag> {
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WithSharedManagedTag>,
        allocation_type: AllocationType,
    ) -> DirectHandleWithSharedManagedTag {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WithSharedManagedTag>>())
                        .cast::<shared_ptr<WithSharedManagedTag>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_plain_with_shared_managed_tag),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = DirectHandleWithSharedManagedTag::from_handle(cast::<
            Managed<WithSharedManagedTag>,
            Foreign,
            _,
            Handle_2<Managed<WithSharedManagedTag>>,
        >(isolate.factory().new_foreign::<{
            WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG
        }>(
            destructor.raw() as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_plain),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl CppGCManaged<DeleteNative> {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteNative>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<DeleteNative>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DeleteNative>>()).cast::<shared_ptr<DeleteNative>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<v8_isolate::Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_DELETE_NATIVE_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_delete_native),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<DeleteNative>, CppGCManagedBase, _, Tagged<CppGCManaged<DeleteNative>>>(raw),
            isolate,
        )
    }
}

impl CppGCManaged<DeleteCounter> {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DeleteCounter>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<DeleteCounter>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DeleteCounter>>()).cast::<shared_ptr<DeleteCounter>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<v8_isolate::Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_DELETE_COUNTER_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_plain_delete_counter),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<DeleteCounter>, CppGCManagedBase, _, Tagged<CppGCManaged<DeleteCounter>>>(raw),
            isolate,
        )
    }
}
