// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-callbacks-inl.h, src/heap/gc-callbacks.h

use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_profiler;
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
use crate::include::v8_isolate::Isolate;
use crate::lib::algorithm::find_if_ptr___wrap_iter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::vector::{VectorCallbackData, VectorCallbackData_2};
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::safepoint_table::New;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::visitors::RootVisitor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacks {
    pub callbacks: VectorCallbackData,
}

impl GCCallbacks {
    #[inline]
    pub unsafe fn new() -> Self { Self { callbacks: VectorCallbackData::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorCallbackData::destroy(&raw mut (*this).callbacks); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksCallbackData {
    pub callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    pub isolate: *mut Isolate,
    pub gc_type: GCType,
    pub user_data: *mut rt::c_void,
}

impl GCCallbacksCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: *mut Isolate,
        gc_type: GCType,
        user_data: *mut rt::c_void,
    ) -> Self {
        Self { callback, isolate, gc_type, user_data }
    }
}

impl GCCallbacks {
    #[inline]
    pub unsafe fn add(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: *mut Isolate,
        gc_type: GCType,
        data: *mut rt::c_void,
    ) {
        VectorCallbackData::emplace_back_ref_ref::<
            Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
            *mut Isolate,
            GCType,
            *mut rt::c_void,
        >(&raw mut (*this).callbacks, callback, isolate, gc_type, data);
    }

    #[inline]
    pub unsafe fn remove(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = Self::find_callback(this, callback, data);
        *it.deref() = *VectorCallbackData::back(&raw mut (*this).callbacks);
        VectorCallbackData::pop_back(&raw mut (*this).callbacks);
    }

    #[inline]
    pub unsafe fn invoke(this: *const Self, gc_type: GCType, gc_callback_flags: GCCallbackFlags) {
        for callback_data in rt::each(
            VectorCallbackData::begin_const(&raw const (*this).callbacks).__i,
            VectorCallbackData::end_const(&raw const (*this).callbacks).__i,
        ) {
            if (gc_type & (*callback_data).gc_type) as i32 != 0 {
                rt::known((*callback_data).callback)(
                    (*callback_data).isolate,
                    gc_type,
                    gc_callback_flags,
                    (*callback_data).user_data,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { VectorCallbackData::empty(&raw const (*this).callbacks) }

    #[inline]
    pub unsafe fn find_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __wrap_iter<*mut GCCallbacksCallbackData> {
        find_if_ptr___wrap_iter::<*mut GCCallbacksCallbackData, GCCallbacksFindCallbackClosure>(
            VectorCallbackData::begin(&raw mut (*this).callbacks),
            VectorCallbackData::end(&raw mut (*this).callbacks),
            GCCallbacksFindCallbackClosure { callback, data },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksFindCallbackClosure {
    pub callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl GCCallbacksFindCallbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, callback_data: *mut GCCallbacksCallbackData) -> bool {
        rt::fn_address((*callback_data).callback) == rt::fn_address((*this).callback)
            && (*callback_data).user_data == (*this).data
    }
}

impl
    New<
        Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        *mut Isolate,
        GCType,
        *mut rt::c_void,
    > for GCCallbacksCallbackData
{
    #[inline(always)]
    unsafe fn new(
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: *mut Isolate,
        gc_type: GCType,
        user_data: *mut rt::c_void,
    ) -> Self {
        GCCallbacksCallbackData::new(callback, isolate, gc_type, user_data)
    }
}

impl Call<*mut GCCallbacksCallbackData, bool, 0, (), 0> for GCCallbacksFindCallbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, callback_data: *mut GCCallbacksCallbackData) -> bool {
        GCCallbacksFindCallbackClosure::call(this, callback_data)
    }
}

/// This interface allows to extend the GC to consider more roots during a GC
/// cycle. This allows us to avoid the use of handles in C++ objects.
///
/// During a GC the `iterate()` method will be invoked with the GC's RootVisitor
/// passed in as argument. The implementer of this interface needs to invoke the
/// visitor on each unhandlified pointer in the object. The GC will both keep the
/// referenced object alive and also updates its address if the object gets
/// relocated. Note that in order to do so `iterate()` may be invoked more than
/// once per GC.
///
/// Users can also override `gc_epilogue_in_safepoint`. This method gets called once
/// at the end of a GC.
///
/// Note that an object implementing GCRootsProvider still needs to be registered
/// with a thread (=LocalHeap/LocalIsolate) using GCRootsProviderScope. Some
/// roots like e.g. IdentityMap are passed around between threads, such objects
/// can be registered on a global list in Heap using
/// Heap::add_global_gc_roots_provider.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCRootsProvider {
    pub vptr: *const rt::Table,
}

impl GCRootsProvider {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GC_ROOTS_PROVIDER_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn gc_epilogue_in_safepoint(this: *mut Self, gc_type: GCType) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCRootsProviderVtable {
    pub destroy: unsafe fn(*mut GCRootsProvider),
    pub delete: unsafe fn(*mut GCRootsProvider),
    pub iterate: unsafe fn(*mut GCRootsProvider, *mut RootVisitor),
    pub gc_epilogue_in_safepoint: unsafe fn(*mut GCRootsProvider, GCType),
}

pub static GC_ROOTS_PROVIDER_VTABLE: rt::Const<(rt::VTable<GCRootsProviderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCRootsProviderVtable {
        destroy: GCRootsProvider::destroy,
        delete: |p0| unsafe {
            GCRootsProvider::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate: |p0, p1| rt::pure_virtual(),
        gc_epilogue_in_safepoint: GCRootsProvider::gc_epilogue_in_safepoint,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepoint {
    pub callbacks: VectorCallbackData_2,
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn new() -> Self { Self { callbacks: VectorCallbackData_2::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorCallbackData_2::destroy(&raw mut (*this).callbacks); }
}

pub type GCCallbacksInSafepointGCType = u32;
impl GCCallbacksInSafepoint {
    pub const LOCAL: GCCallbacksInSafepointGCType = 1 << 0;
    pub const SHARED: GCCallbacksInSafepointGCType = 1 << 1;
    pub const ALL: GCCallbacksInSafepointGCType = Self::LOCAL | Self::SHARED;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepointCallbackData {
    pub callback: Option<unsafe fn(*mut rt::c_void)>,
    pub user_data: *mut rt::c_void,
    pub gc_type: GCCallbacksInSafepointGCType,
}

impl GCCallbacksInSafepointCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe fn(*mut rt::c_void)>,
        user_data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) -> Self {
        Self { callback, user_data, gc_type }
    }
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn add(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        VectorCallbackData_2::emplace_back_21::<
            Option<unsafe fn(*mut rt::c_void)>,
            *mut rt::c_void,
            GCCallbacksInSafepointGCType,
        >(&raw mut (*this).callbacks, callback, data, gc_type);
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, callback: Option<unsafe fn(*mut rt::c_void)>, data: *mut rt::c_void) {
        let it = Self::find_callback(this, callback, data);
        GCCallbacksInSafepointCallbackData::assign(it.deref(), VectorCallbackData_2::back(&raw mut (*this).callbacks));
        VectorCallbackData_2::pop_back(&raw mut (*this).callbacks);
    }

    #[inline]
    pub unsafe fn invoke(this: *const Self, gc_type: GCCallbacksInSafepointGCType) {
        for callback_data in rt::each(
            VectorCallbackData_2::begin_const(&raw const (*this).callbacks).__i,
            VectorCallbackData_2::end_const(&raw const (*this).callbacks).__i,
        ) {
            if ((*callback_data).gc_type & gc_type) as i32 != 0 {
                rt::known((*callback_data).callback)((*callback_data).user_data);
            }
        }
    }
}

impl GCCallbacksInSafepointCallbackData {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).callback = (*p1).callback;
        (*this).user_data = (*p1).user_data;
        (*this).gc_type = (*p1).gc_type;
        this
    }
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn find_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __wrap_iter<*mut GCCallbacksInSafepointCallbackData> {
        find_if_ptr___wrap_iter::<*mut GCCallbacksInSafepointCallbackData, GCCallbacksInSafepointFindCallbackClosure>(
            VectorCallbackData_2::begin(&raw mut (*this).callbacks),
            VectorCallbackData_2::end(&raw mut (*this).callbacks),
            GCCallbacksInSafepointFindCallbackClosure { callback, data },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepointFindCallbackClosure {
    pub callback: Option<unsafe fn(*mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl GCCallbacksInSafepointFindCallbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, callback_data: *mut GCCallbacksInSafepointCallbackData) -> bool {
        rt::fn_address((*callback_data).callback) == rt::fn_address((*this).callback)
            && (*callback_data).user_data == (*this).data
    }
}

impl v8_profiler::New<Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void, GCCallbacksInSafepointGCType>
    for GCCallbacksInSafepointCallbackData
{
    #[inline(always)]
    unsafe fn new(
        callback: Option<unsafe fn(*mut rt::c_void)>,
        user_data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) -> Self {
        GCCallbacksInSafepointCallbackData::new(callback, user_data, gc_type)
    }
}

impl Call<*mut GCCallbacksInSafepointCallbackData, bool, 0, (), 0> for GCCallbacksInSafepointFindCallbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, callback_data: *mut GCCallbacksInSafepointCallbackData) -> bool {
        GCCallbacksInSafepointFindCallbackClosure::call(this, callback_data)
    }
}

/// GCRootsProviderScope registers a C++ object implementing the GCRootsProvider
/// with the current thread (=LocalHeap/LocalIsolate) for the duration of the
/// scope.
///
/// In every GC happening inside this scope, the GC will invoke the registered
/// GCRootsProvider for all threads. See GCRootsProvider for more details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCRootsProviderScope {
    pub local_heap: *mut LocalHeap,
}

impl rt::Destroy for GCRootsProviderScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCRootsProviderScope) { GCRootsProviderScope::destroy(this) }
}

impl GCRootsProviderScope {
    #[inline(always)]
    pub unsafe fn new(local_heap: *mut LocalHeap, provider: *mut GCRootsProvider) -> Self {
        let this = Self { local_heap };
        <SmallVector<*mut GCRootsProvider, 4>>::push_back(&raw mut (*this.local_heap).roots_providers, provider);
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<*mut GCRootsProvider, 4>>::pop_back(&raw mut (*(*this).local_heap).roots_providers, 1);
    }
}
