//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/shared_count.h

use crate::imports::{__Cr_dtor_18b25, __Cr_dtor_ae4bc, __release_weak, __shared_count_VTABLE, __shared_weak_count_VTABLE};

// NOTE: Relaxed and acq/rel atomics (for increment and decrement respectively)
// should be sufficient for thread safety.
// See https://llvm.org/PR22803

#[inline]
pub unsafe fn __libcpp_atomic_refcount_increment_isize(__t: *mut isize) -> isize {
    rt::atomic_add_fetch(__t, 1isize, 0i32)
}

#[inline]
pub unsafe fn __libcpp_atomic_refcount_decrement_isize(__t: *mut isize) -> isize {
    rt::atomic_add_fetch(__t, -1isize, 4i32)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_count_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_count),
    pub delete: unsafe extern "C" fn(*mut __shared_count),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_count),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_count {
    pub vptr: *const rt::Table,
    pub __shared_owners_: isize,
}

impl rt::Destroy for __shared_count {
    #[inline(always)]
    unsafe fn destroy(this: *mut __shared_count) { __Cr_dtor_18b25(this) }
}

pub static __shared_count_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"NSt4__Cr14__shared_countE"));

impl __shared_count {
    #[inline]
    pub unsafe fn new(__refs: isize) -> Self {
        Self { vptr: (__shared_count_VTABLE.p() as *const usize).add(2) as *const rt::Table, __shared_owners_: __refs }
    }

    #[inline]
    pub unsafe fn __add_shared(this: *mut Self) {
        __libcpp_atomic_refcount_increment_isize(&raw mut (*this).__shared_owners_);
    }

    #[inline]
    pub unsafe fn __release_shared(this: *mut Self) -> bool {
        if __libcpp_atomic_refcount_decrement_isize(&raw mut (*this).__shared_owners_) == -1 {
            ((**(this as *const *const __shared_count_vtable)).__on_zero_shared)(this);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn use_count(this: *const Self) -> isize {
        rt::atomic_load(&raw const (*this).__shared_owners_, 0i32).wrapping_add(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_weak_count {
    pub base: __shared_count,
    pub __shared_weak_owners_: isize,
}

impl rt::Destroy for __shared_weak_count {
    #[inline(always)]
    unsafe fn destroy(this: *mut __shared_weak_count) { __Cr_dtor_ae4bc(this) }
}

pub static __shared_weak_count_TYPE_INFO: rt::Const<rt::TypeInfo<rt::Bases<1>>> =
    rt::Const::new(rt::TypeInfo::with_bases(
        c"NSt4__Cr19__shared_weak_countE",
        0,
        [rt::BaseInfo::at(__shared_count_TYPE_INFO.p(), 0, false)],
    ));

impl __shared_weak_count {
    #[inline]
    pub unsafe fn new(__refs: isize) -> Self {
        let mut this = Self { base: __shared_count::new(__refs), __shared_weak_owners_: __refs };
        this.base.vptr = (__shared_weak_count_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __add_shared(this: *mut Self) { __shared_count::__add_shared(this as *mut __shared_count); }

    #[inline]
    pub unsafe fn __add_weak(this: *mut Self) {
        __libcpp_atomic_refcount_increment_isize(&raw mut (*this).__shared_weak_owners_);
    }

    #[inline]
    pub unsafe fn __release_shared(this: *mut Self) {
        if __shared_count::__release_shared(this as *mut __shared_count) {
            __release_weak(this);
        }
    }

    #[inline]
    pub unsafe fn use_count(this: *const Self) -> isize { __shared_count::use_count(this as *const __shared_count) }
}
