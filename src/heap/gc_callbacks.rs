// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-callbacks-inl.h, src/heap/gc-callbacks.h

use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
use crate::include::v8_isolate::Isolate;
use crate::lib::algorithm::find_if_wrap_iter_wrap_iter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::visitors::RootVisitor;
use rt::{Place as _, Ptr, Text as _};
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
    pub unsafe fn destroy(&self) { self.callbacks.destroy(); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksCallbackData {
    pub callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    pub isolate: Ptr<Isolate>,
    pub gc_type: GCType,
    pub user_data: Ptr<rt::c_void>,
}

#[cfg(not(feature = "libv8.so"))]
impl GCCallbacksCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        user_data: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback, isolate, gc_type, user_data }
    }
}

impl GCCallbacks {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add(
        &self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        data: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(callback.is_some());
        // DCHECK_EQ(callbacks.end(), find_callback(callback, data));
        self.callbacks
            .emplace_back_ref_ref::<Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>, _, _, _>(
                callback, isolate, gc_type, data,
            );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn remove(
        &self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let it = self.find_callback(callback, data);
        // DCHECK_NE(callbacks.end(), it);
        *it.deref().m() = *self.callbacks.back_mut();
        self.callbacks.pop_back();
    }

    #[inline]
    pub unsafe fn invoke(&self, gc_type: GCType, gc_callback_flags: GCCallbackFlags) {
        for callback_data in rt::each(self.callbacks.begin().__i, self.callbacks.end().__i) {
            if (gc_type & callback_data.gc_type) as i32 != 0 {
                // DCHECK(!AllowJavascriptExecution::is_allowed(isolate));
                // DCHECK(!AllowJSObjectModification::is_allowed(isolate));
                rt::known(callback_data.callback)(
                    callback_data.isolate.raw(),
                    gc_type,
                    gc_callback_flags,
                    callback_data.user_data.raw(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.callbacks.empty() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn find_callback(
        &self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) -> __wrap_iter<Ptr<GCCallbacksCallbackData>> {
        find_if_wrap_iter_wrap_iter(
            self.callbacks.begin_mut(),
            self.callbacks.end_mut(),
            move |callback_data: Ptr<GCCallbacksCallbackData>| {
                rt::fn_address(callback_data.callback) == rt::fn_address(callback) && callback_data.user_data == data
            },
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCCallbacksCallbackData as NewWithIsolateAndState<Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>, Ptr<Isolate>, GCType, Ptr<rt::c_void>>: new(callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>, isolate: Ptr<Isolate>, gc_type: GCType, user_data: Ptr<rt::c_void>) -> Self = Self::new);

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
    pub vptr: Ptr<rt::Table>,
}

impl GCRootsProvider {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(GC_ROOTS_PROVIDER_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        ((*self.p().cast::<Ptr<GCRootsProviderVtable>>()).iterate)(self.p().raw(), v.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_gc_epilogue_in_safepoint(&self, gc_type: GCType) {
        ((*self.p().cast::<Ptr<GCRootsProviderVtable>>()).gc_epilogue_in_safepoint)(self.p().raw(), gc_type)
    }

    #[inline]
    pub unsafe fn gc_epilogue_in_safepoint(&self, gc_type: GCType) {}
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate: |p0, p1| rt::pure_virtual(),
        gc_epilogue_in_safepoint: |p0, p1| unsafe { (*p0).gc_epilogue_in_safepoint(p1) },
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
    pub unsafe fn destroy(&self) { self.callbacks.destroy(); }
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
    pub user_data: Ptr<rt::c_void>,
    pub gc_type: GCCallbacksInSafepointGCType,
}

#[cfg(not(feature = "libv8.so"))]
impl GCCallbacksInSafepointCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe fn(*mut rt::c_void)>,
        user_data: Ptr<rt::c_void>,
        gc_type: GCCallbacksInSafepointGCType,
    ) -> Self {
        Self { callback, user_data, gc_type }
    }
}

impl GCCallbacksInSafepoint {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        rt::dcheck!(callback.is_some());
        // DCHECK_EQ(callbacks.end(), find_callback(callback, data));
        self.callbacks.emplace_back_with_3_args::<Option<unsafe fn(*mut rt::c_void)>, _, _>(callback, data, gc_type);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn remove(&self, callback: Option<unsafe fn(*mut rt::c_void)>, data: Ptr<rt::c_void>) {
        let it = self.find_callback(callback, data);
        // DCHECK_NE(callbacks.end(), it);
        it.deref().assign(self.callbacks.back_mut());
        self.callbacks.pop_back();
    }

    #[inline]
    pub unsafe fn invoke(&self, gc_type: GCCallbacksInSafepointGCType) {
        for callback_data in rt::each(self.callbacks.begin().__i, self.callbacks.end().__i) {
            if (callback_data.gc_type & gc_type) as i32 != 0 {
                rt::known(callback_data.callback)(callback_data.user_data.raw());
            }
        }
    }
}

impl GCCallbacksInSafepointCallbackData {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().callback = other.callback;
        self.m().user_data = other.user_data;
        self.m().gc_type = other.gc_type;
        self.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn find_callback(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) -> __wrap_iter<Ptr<GCCallbacksInSafepointCallbackData>> {
        find_if_wrap_iter_wrap_iter(
            self.callbacks.begin_mut(),
            self.callbacks.end_mut(),
            move |callback_data: Ptr<GCCallbacksInSafepointCallbackData>| {
                rt::fn_address(callback_data.callback) == rt::fn_address(callback) && callback_data.user_data == data
            },
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCCallbacksInSafepointCallbackData as NewWith3Values<Option<unsafe fn(*mut rt::c_void)>, Ptr<rt::c_void>, GCCallbacksInSafepointGCType>: new(callback: Option<unsafe fn(*mut rt::c_void)>, user_data: Ptr<rt::c_void>, gc_type: GCCallbacksInSafepointGCType) -> Self = Self::new);

/// GCRootsProviderScope registers a C++ object implementing the GCRootsProvider
/// with the current thread (=LocalHeap/LocalIsolate) for the duration of the
/// scope.
///
/// In every GC happening inside this scope, the GC will invoke the registered
/// GCRootsProvider for all threads. See GCRootsProvider for more details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCRootsProviderScope {
    pub local_heap: Ptr<LocalHeap>,
}

impl rt::Destroy for GCRootsProviderScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCRootsProviderScope) { GCRootsProviderScope::destroy(&*this) }
}

impl GCRootsProviderScope {
    #[inline(always)]
    pub unsafe fn new(local_heap: Ptr<LocalHeap>, provider: Ptr<GCRootsProvider>) -> Self {
        let this = Self { local_heap };
        this.local_heap.roots_providers.push_back(provider);
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(&self) {
        // DCHECK_EQ(provider, local_heap->roots_providers.back());
        self.local_heap.roots_providers.pop_back(1);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/gc_callbacks.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
