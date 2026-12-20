// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-callbacks-inl.h, src/heap/gc-callbacks.h

use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
use crate::include::v8_isolate::Isolate;
use crate::lib::algorithm::find_if_wrap_iter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::small_vector::SmallVector;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::visitors::RootVisitor;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{NewWith3Values, NewWithIsolateAndState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacks {
    pub callbacks: vector<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>,
}

impl GCCallbacks {
    #[inline]
    pub unsafe fn new() -> Self { Self { callbacks: vector::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).callbacks); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksCallbackData {
    pub callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    pub isolate: *mut Isolate,
    pub gc_type: GCType,
    pub user_data: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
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
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: *mut Isolate,
        gc_type: GCType,
        data: *mut rt::c_void,
    ) {
        rt::dcheck!(callback.is_some());
        // DCHECK_EQ(callbacks.end(), find_callback(callback, data));
        vector::emplace_back_ref_ref::<
            Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
            _,
            _,
            _,
        >(&raw mut (*this).callbacks, callback, isolate, gc_type, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn remove(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = Self::find_callback(this, callback, data);
        // DCHECK_NE(callbacks.end(), it);
        *it.deref() = *vector::back_mut(&raw mut (*this).callbacks);
        vector::pop_back(&raw mut (*this).callbacks);
    }

    #[inline]
    pub unsafe fn invoke(this: *const Self, gc_type: GCType, gc_callback_flags: GCCallbackFlags) {
        for callback_data in
            rt::each(vector::begin(&raw const (*this).callbacks).__i, vector::end(&raw const (*this).callbacks).__i)
        {
            if (gc_type & (*callback_data).gc_type) as i32 != 0 {
                // DCHECK(!AllowJavascriptExecution::is_allowed(isolate));
                // DCHECK(!AllowJSObjectModification::is_allowed(isolate));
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
    pub unsafe fn is_empty(this: *const Self) -> bool { vector::empty(&raw const (*this).callbacks) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn find_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __wrap_iter<*mut GCCallbacksCallbackData> {
        find_if_wrap_iter(
            vector::begin_mut(&raw mut (*this).callbacks),
            vector::end_mut(&raw mut (*this).callbacks),
            move |callback_data: *mut GCCallbacksCallbackData| {
                rt::fn_address((*callback_data).callback) == rt::fn_address(callback)
                    && (*callback_data).user_data == data
            },
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCCallbacksCallbackData as NewWithIsolateAndState<Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>, *mut Isolate, GCType, *mut rt::c_void>: new(callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>, isolate: *mut Isolate, gc_type: GCType, user_data: *mut rt::c_void) -> Self = Self::new);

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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(GC_ROOTS_PROVIDER_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(this as *const *const GCRootsProviderVtable)).iterate)(this, v)
    }

    #[inline(always)]
    pub unsafe fn dyn_gc_epilogue_in_safepoint(this: *mut Self, gc_type: GCType) {
        ((**(this as *const *const GCRootsProviderVtable)).gc_epilogue_in_safepoint)(this, gc_type)
    }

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
    type_info: ptr::null(),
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
    pub callbacks: vector<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>,
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn new() -> Self { Self { callbacks: vector::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).callbacks); }
}

pub type GCCallbacksInSafepointGCType = u32;
impl GCCallbacksInSafepoint {
    pub const LOCAL: GCCallbacksInSafepointGCType = 1 << 0;
    pub const SHARED: GCCallbacksInSafepointGCType = 1 << 1;
    pub const ALL: GCCallbacksInSafepointGCType = Self::LOCAL | Self::SHARED;
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepointCallbackData {
    pub callback: Option<unsafe fn(*mut rt::c_void)>,
    pub user_data: *mut rt::c_void,
    pub gc_type: GCCallbacksInSafepointGCType,
}

#[cfg(not(feature = "libv8.so"))]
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
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        rt::dcheck!(callback.is_some());
        // DCHECK_EQ(callbacks.end(), find_callback(callback, data));
        vector::emplace_back_with_3_args::<Option<unsafe fn(*mut rt::c_void)>, _, _>(
            &raw mut (*this).callbacks,
            callback,
            data,
            gc_type,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn remove(this: *mut Self, callback: Option<unsafe fn(*mut rt::c_void)>, data: *mut rt::c_void) {
        let it = Self::find_callback(this, callback, data);
        // DCHECK_NE(callbacks.end(), it);
        GCCallbacksInSafepointCallbackData::assign(it.deref(), vector::back_mut(&raw mut (*this).callbacks));
        vector::pop_back(&raw mut (*this).callbacks);
    }

    #[inline]
    pub unsafe fn invoke(this: *const Self, gc_type: GCCallbacksInSafepointGCType) {
        for callback_data in
            rt::each(vector::begin(&raw const (*this).callbacks).__i, vector::end(&raw const (*this).callbacks).__i)
        {
            if ((*callback_data).gc_type & gc_type) as i32 != 0 {
                rt::known((*callback_data).callback)((*callback_data).user_data);
            }
        }
    }
}

impl GCCallbacksInSafepointCallbackData {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).callback = (*other).callback;
        (*this).user_data = (*other).user_data;
        (*this).gc_type = (*other).gc_type;
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn find_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __wrap_iter<*mut GCCallbacksInSafepointCallbackData> {
        find_if_wrap_iter(
            vector::begin_mut(&raw mut (*this).callbacks),
            vector::end_mut(&raw mut (*this).callbacks),
            move |callback_data: *mut GCCallbacksInSafepointCallbackData| {
                rt::fn_address((*callback_data).callback) == rt::fn_address(callback)
                    && (*callback_data).user_data == data
            },
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCCallbacksInSafepointCallbackData as NewWith3Values<Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void, GCCallbacksInSafepointGCType, (), ()>: new(callback: Option<unsafe fn(*mut rt::c_void)>, user_data: *mut rt::c_void, gc_type: GCCallbacksInSafepointGCType) -> Self = Self::new);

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
        SmallVector::push_back(&raw mut (*this.local_heap).roots_providers, provider);
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        // DCHECK_EQ(provider, local_heap->roots_providers.back());
        SmallVector::pop_back(&raw mut (*(*this).local_heap).roots_providers, 1);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/gc_callbacks.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
