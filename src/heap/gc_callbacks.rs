// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-callbacks-inl.h, src/heap/gc-callbacks.h

use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
use crate::include::v8_isolate::Isolate;
use crate::src::base::small_vector::SmallVector_GCRootsProvider_ptr_4;
use crate::src::copies::lib::__algorithm::find_if::{find_if_4326, find_if_84a5};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_CallbackData_ptr_855c7, __Cr___wrap_iter_CallbackData_ptr_f6f0e,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_CallbackData_193c2, __Cr_vector_CallbackData_bed9e};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::visitors::RootVisitor;

impl GCRootsProviderScope {
    #[inline(always)]
    pub unsafe fn new(local_heap: *mut LocalHeap, provider: *mut GCRootsProvider) -> Self {
        let this = Self { local_heap_: local_heap };
        SmallVector_GCRootsProvider_ptr_4::push_back(&raw mut (*this.local_heap_).roots_providers_, provider);
        this
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_GCRootsProvider_ptr_4::pop_back(&raw mut (*(*this).local_heap_).roots_providers_, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacks {
    pub callbacks_: __Cr_vector_CallbackData_193c2,
}

impl GCCallbacks {
    #[inline]
    pub unsafe fn new() -> Self { Self { callbacks_: __Cr_vector_CallbackData_193c2::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_CallbackData_193c2::dtor(&raw mut (*this).callbacks_); }

    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        mut callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        mut isolate: *mut Isolate,
        mut gc_type: GCType,
        mut data: *mut rt::c_void,
    ) {
        __Cr_vector_CallbackData_193c2::emplace_back_fn_ref_5c56(
            &raw mut (*this).callbacks_,
            &raw mut callback,
            &raw mut isolate,
            &raw mut gc_type,
            &raw mut data,
        );
    }

    #[inline]
    pub unsafe fn Remove(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = Self::FindCallback(this, callback, data);
        *it.op_deref() = *__Cr_vector_CallbackData_193c2::back(&raw mut (*this).callbacks_);
        __Cr_vector_CallbackData_193c2::pop_back(&raw mut (*this).callbacks_);
    }

    #[inline]
    pub unsafe fn Invoke(this: *const Self, gc_type: GCType, gc_callback_flags: GCCallbackFlags) {
        for callback_data in rt::each(
            __Cr_vector_CallbackData_193c2::begin_const(&raw const (*this).callbacks_).__i_,
            __Cr_vector_CallbackData_193c2::end_const(&raw const (*this).callbacks_).__i_,
        ) {
            if (gc_type as i32 & (*callback_data).gc_type as i32) != 0 {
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
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        __Cr_vector_CallbackData_193c2::empty(&raw const (*this).callbacks_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacks_CallbackData {
    pub callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    pub isolate: *mut Isolate,
    pub gc_type: GCType,
    pub user_data: *mut rt::c_void,
}

impl GCCallbacks_CallbackData {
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
    pub unsafe fn FindCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __Cr___wrap_iter_CallbackData_ptr_855c7 {
        find_if_84a5(
            __Cr_vector_CallbackData_193c2::begin(&raw mut (*this).callbacks_),
            __Cr_vector_CallbackData_193c2::end(&raw mut (*this).callbacks_),
            GCCallbacks_FindCallback_Lambda { callback, data },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacks_FindCallback_Lambda {
    pub callback: Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl GCCallbacks_FindCallback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, callback_data: *mut GCCallbacks_CallbackData) -> bool {
        rt::fn_address((*callback_data).callback) == rt::fn_address((*this).callback)
            && (*callback_data).user_data == (*this).data
    }
}

pub static GCRootsProvider_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal15GCRootsProviderE"));

// This interface allows to extend the GC to consider more roots during a GC
// cycle. This allows us to avoid the use of handles in C++ objects.
//
// During a GC the `Iterate()` method will be invoked with the GC's RootVisitor
// passed in as argument. The implementer of this interface needs to invoke the
// visitor on each unhandlified pointer in the object. The GC will both keep the
// referenced object alive and also updates its address if the object gets
// relocated. Note that in order to do so `Iterate()` may be invoked more than
// once per GC.
//
// Users can also override `GCEpilogueInSafepoint`. This method gets called once
// at the end of a GC.
//
// Note that an object implementing GCRootsProvider still needs to be registered
// with a thread (=LocalHeap/LocalIsolate) using GCRootsProviderScope. Some
// roots like e.g. IdentityMap are passed around between threads, such objects
// can be registered on a global list in Heap using
// Heap::AddGlobalGCRootsProvider.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCRootsProvider_vtable {
    pub destroy: unsafe fn(*mut GCRootsProvider),
    pub delete: unsafe fn(*mut GCRootsProvider),
    pub Iterate: unsafe fn(*mut GCRootsProvider, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut GCRootsProvider, GCType),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCRootsProvider {
    pub vptr: *const rt::Table,
}

pub static GCRootsProvider_VTABLE: rt::Const<(rt::VTable<GCRootsProvider_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GCRootsProvider_TYPE_INFO.p(),
    slots: GCRootsProvider_vtable {
        destroy: GCRootsProvider::dtor,
        delete: |p0| unsafe {
            GCRootsProvider::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Iterate: |p0, p1| rt::pure_virtual(),
        GCEpilogueInSafepoint: GCRootsProvider::GCEpilogueInSafepoint,
    },
},));

impl GCRootsProvider {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GCRootsProvider_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn GCEpilogueInSafepoint(this: *mut Self, gc_type: GCType) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepoint {
    pub callbacks_: __Cr_vector_CallbackData_bed9e,
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn new() -> Self { Self { callbacks_: __Cr_vector_CallbackData_bed9e::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_CallbackData_bed9e::dtor(&raw mut (*this).callbacks_); }
}

pub type GCCallbacksInSafepoint_GCType = u32;
impl GCCallbacksInSafepoint {
    pub const kLocal: GCCallbacksInSafepoint_GCType = 1 << 0;
    pub const kShared: GCCallbacksInSafepoint_GCType = 1 << 1;
    pub const kAll: GCCallbacksInSafepoint_GCType = GCCallbacksInSafepoint::kLocal | GCCallbacksInSafepoint::kShared;

    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        mut callback: Option<unsafe fn(*mut rt::c_void)>,
        mut data: *mut rt::c_void,
        mut gc_type: GCCallbacksInSafepoint_GCType,
    ) {
        __Cr_vector_CallbackData_bed9e::emplace_back_fn_ref_void_ptr_ref_GCType_ref(
            &raw mut (*this).callbacks_,
            &raw mut callback,
            &raw mut data,
            &raw mut gc_type,
        );
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, callback: Option<unsafe fn(*mut rt::c_void)>, data: *mut rt::c_void) {
        let it = Self::FindCallback(this, callback, data);
        GCCallbacksInSafepoint_CallbackData::op_assign(
            it.op_deref(),
            __Cr_vector_CallbackData_bed9e::back(&raw mut (*this).callbacks_),
        );
        __Cr_vector_CallbackData_bed9e::pop_back(&raw mut (*this).callbacks_);
    }

    #[inline]
    pub unsafe fn Invoke(this: *const Self, gc_type: GCCallbacksInSafepoint_GCType) {
        for callback_data in rt::each(
            __Cr_vector_CallbackData_bed9e::begin_const(&raw const (*this).callbacks_).__i_,
            __Cr_vector_CallbackData_bed9e::end_const(&raw const (*this).callbacks_).__i_,
        ) {
            if ((*callback_data).gc_type_ as i32 & gc_type as i32) != 0 {
                rt::known((*callback_data).callback)((*callback_data).user_data);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepoint_CallbackData {
    pub callback: Option<unsafe fn(*mut rt::c_void)>,
    pub user_data: *mut rt::c_void,
    pub gc_type_: GCCallbacksInSafepoint_GCType,
}

impl GCCallbacksInSafepoint_CallbackData {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).callback = (*p1).callback;
        (*this).user_data = (*p1).user_data;
        (*this).gc_type_ = (*p1).gc_type_;
        this
    }

    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe fn(*mut rt::c_void)>,
        user_data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepoint_GCType,
    ) -> Self {
        Self { callback, user_data, gc_type_: gc_type }
    }
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn FindCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __Cr___wrap_iter_CallbackData_ptr_f6f0e {
        find_if_4326(
            __Cr_vector_CallbackData_bed9e::begin(&raw mut (*this).callbacks_),
            __Cr_vector_CallbackData_bed9e::end(&raw mut (*this).callbacks_),
            GCCallbacksInSafepoint_FindCallback_Lambda { callback, data },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepoint_FindCallback_Lambda {
    pub callback: Option<unsafe fn(*mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl GCCallbacksInSafepoint_FindCallback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, callback_data: *mut GCCallbacksInSafepoint_CallbackData) -> bool {
        rt::fn_address((*callback_data).callback) == rt::fn_address((*this).callback)
            && (*callback_data).user_data == (*this).data
    }
}

// GCRootsProviderScope registers a C++ object implementing the GCRootsProvider
// with the current thread (=LocalHeap/LocalIsolate) for the duration of the
// scope.
//
// In every GC happening inside this scope, the GC will invoke the registered
// GCRootsProvider for all threads. See GCRootsProvider for more details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCRootsProviderScope {
    pub local_heap_: *mut LocalHeap,
}

impl rt::Destroy for GCRootsProviderScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCRootsProviderScope) { GCRootsProviderScope::dtor(this) }
}
