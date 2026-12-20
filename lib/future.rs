// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/future

use crate::imports::{
    __Cr_dtor_18b25, __Cr_dtor_28e51, __assoc_sub_state_VTABLE, __execute, __libcpp_verbose_abort_ade8d, __sub_wait,
    ctor_exception_ptr_ref, detach, notify_all, rethrow_exception, std__dtor_4e3d4, wait,
};
use crate::lib::__condition_variable::condition_variable::condition_variable;
use crate::lib::__exception::exception_ptr::{exception_ptr, op_ne};
use crate::lib::__memory::shared_count::__shared_count;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_3dab3;
use crate::lib::__mutex::lock_guard::lock_guard_mutex;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__mutex::unique_lock::unique_lock_mutex;
use crate::lib::__thread::thread::thread;
use crate::lib::__type_traits::invoke::__Cr___invoke_fn_ref_T_T_88_e6805;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef;
use crate::lib::tuple::tuple_fn_i32_FunctionRef_fn;
use crate::src::copies::lib::__utility::integer_sequence::__integer_sequence_usize_0_1_2;
use crate::test_::unittests::copies::lib::tuple::{
    get_0_fn_i32_FunctionRef_fn, get_1_fn_i32_FunctionRef_fn, get_2_fn_i32_FunctionRef_fn,
};
use rt::offset_of;

/// enum class future_errc
pub type future_errc = i32;
pub mod future_errc_ {
    pub const future_already_retrieved: i32 = 1;
    pub const promise_already_satisfied: i32 = 2;
    pub const no_state: i32 = 3;
    pub const broken_promise: i32 = 4;
}

/// enum class launch
pub type launch = i32;
pub mod launch_ {
    pub const async_: i32 = 1;
    pub const deferred: i32 = 2;
    pub const any: i32 = async_ | deferred;
}

/// Declared above std::future_error
#[inline]
pub unsafe fn __throw_future_error(__ev: future_errc) -> ! {
    __libcpp_verbose_abort_ade8d(c"future_error was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assoc_sub_state {
    pub base: __shared_count,
    pub __exception_: exception_ptr,
    pub __mut_: mutex,
    pub __cv_: condition_variable,
    pub __state_: u32,
}

impl __assoc_sub_state {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = (__assoc_sub_state_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        __Cr_dtor_28e51(&raw mut (*this).__cv_);
        std__dtor_4e3d4(&raw mut (*this).__exception_);
        __Cr_dtor_18b25(this as *mut __shared_count);
    }
}

pub type __assoc_sub_state_Enum = u32;
impl __assoc_sub_state {
    pub const __constructed: __assoc_sub_state_Enum = 1;
    pub const __future_attached: __assoc_sub_state_Enum = 2;
    pub const ready: __assoc_sub_state_Enum = 4;
    pub const deferred: __assoc_sub_state_Enum = 8;

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: __shared_count::new(0),
            __exception_: exception_ptr::new(),
            __mut_: mutex::new(),
            __cv_: condition_variable::new(),
            __state_: 0,
        };
        this.base.vptr = (__assoc_sub_state_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __has_value(this: *const Self) -> bool {
        ((*this).__state_ & Self::__constructed) != 0
            || op_ne(
                &raw const (*this).__exception_,
                &rt::scoped(exception_ptr::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            )
    }

    #[inline]
    pub unsafe fn __attach_future(this: *mut Self) {
        rt::local!(lk, lock_guard_mutex);
        lock_guard_mutex::ctor(lk, &raw mut (*this).__mut_);
        let _lk = rt::guard(lk);
        let has_future_attached = ((*this).__state_ & Self::__future_attached) != 0;
        if has_future_attached {
            __throw_future_error(future_errc_::future_already_retrieved);
        }
        __shared_count::__add_shared(this as *mut __shared_count);
        (*this).__state_ |= Self::__future_attached;
    }

    #[inline]
    pub unsafe fn __set_deferred(this: *mut Self) { (*this).__state_ |= Self::deferred; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assoc_state_i32 {
    pub base: __shared_count,
    pub __exception_: exception_ptr,
    pub __mut_: mutex,
    pub __cv_: condition_variable,
    pub __state_: u32,
    pub __value_: rt::Room<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assoc_state_i32_vtable {
    pub destroy: unsafe extern "C" fn(*mut __assoc_state_i32),
    pub delete: unsafe extern "C" fn(*mut __assoc_state_i32),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __assoc_state_i32),
    pub __execute: unsafe extern "C" fn(*mut __assoc_state_i32),
}

unsafe extern "C" fn __assoc_state_i32_VTABLE_0(p0: *mut __assoc_state_i32) { __assoc_state_i32::dtor(p0) }
unsafe extern "C" fn __assoc_state_i32_VTABLE_1(p0: *mut __assoc_state_i32) {
    __assoc_state_i32::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __assoc_state_i32_VTABLE_2(p0: *mut __assoc_state_i32) { __assoc_state_i32::__on_zero_shared(p0) }
unsafe extern "C" fn __assoc_state_i32_VTABLE_3(p0: *mut __assoc_state_i32) { __execute(p0 as *mut __assoc_sub_state) }
pub static __assoc_state_i32_VTABLE: rt::Const<(rt::VTable<__assoc_state_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __assoc_state_i32_vtable {
            destroy: __assoc_state_i32_VTABLE_0,
            delete: __assoc_state_i32_VTABLE_1,
            __on_zero_shared: __assoc_state_i32_VTABLE_2,
            __execute: __assoc_state_i32_VTABLE_3,
        },
    },));

impl __assoc_state_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: rt::zeroed!(__shared_count),
            __exception_: rt::zeroed!(exception_ptr),
            __mut_: rt::zeroed!(mutex),
            __cv_: rt::zeroed!(condition_variable),
            __state_: 0,
            __value_: rt::zeroed!(rt::Room<i32>),
        };
        let made_1 = __assoc_sub_state::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__assoc_sub_state, __state_) + size_of::<u32>(),
        );
        this.base.vptr = &raw const __assoc_state_i32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assoc_sub_state::dtor(this as *mut __assoc_sub_state); }

    pub unsafe fn __on_zero_shared(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const __assoc_state_i32_vtable)).delete)(this);
        }
    }

    pub unsafe fn set_value_i32(this: *mut Self, __arg: *mut i32) {
        let _lk = rt::scoped(unique_lock_mutex::new(&raw mut (*this).__mut_));
        if __assoc_sub_state::__has_value(this as *const __assoc_sub_state) {
            __throw_future_error(future_errc_::promise_already_satisfied);
        }
        rt::new_at(&raw mut (*this).__value_ as *mut i32, *__arg);
        (*this).__state_ |= __assoc_sub_state::__constructed | __assoc_sub_state::ready;
        notify_all(&raw mut (*this).__cv_);
    }

    pub unsafe fn move_(this: *mut Self) -> i32 {
        let mut lk = unique_lock_mutex::new(&raw mut (*this).__mut_);
        let _lk = rt::guard(&raw mut lk);
        __sub_wait(this as *mut __assoc_sub_state, &raw mut lk);
        if op_ne(
            &raw const (*this).__exception_,
            &rt::scoped(exception_ptr::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        ) {
            {
                rt::temp!(t_1, exception_ptr);
                ctor_exception_ptr_ref(t_1.p(), &raw const (*this).__exception_);
                rethrow_exception(t_1.live())
            }
        }
        *(&raw mut (*this).__value_ as *mut i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deferred_assoc_state_i32_d511 {
    pub base: __assoc_state_i32,
    pub __func_: __async_func_fn_i32_FunctionRef_fn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deferred_assoc_state_i32_d511_vtable {
    pub destroy: unsafe extern "C" fn(*mut __deferred_assoc_state_i32_d511),
    pub delete: unsafe extern "C" fn(*mut __deferred_assoc_state_i32_d511),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __deferred_assoc_state_i32_d511),
    pub __execute: unsafe extern "C" fn(*mut __deferred_assoc_state_i32_d511),
}

unsafe extern "C" fn __deferred_assoc_state_i32_d511_VTABLE_0(p0: *mut __deferred_assoc_state_i32_d511) {
    __deferred_assoc_state_i32_d511::dtor(p0)
}
unsafe extern "C" fn __deferred_assoc_state_i32_d511_VTABLE_1(p0: *mut __deferred_assoc_state_i32_d511) {
    __deferred_assoc_state_i32_d511::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __deferred_assoc_state_i32_d511_VTABLE_2(p0: *mut __deferred_assoc_state_i32_d511) {
    __assoc_state_i32::__on_zero_shared(p0 as *mut __assoc_state_i32)
}
unsafe extern "C" fn __deferred_assoc_state_i32_d511_VTABLE_3(p0: *mut __deferred_assoc_state_i32_d511) {
    __deferred_assoc_state_i32_d511::__execute(p0)
}
pub static __deferred_assoc_state_i32_d511_VTABLE: rt::Const<(rt::VTable<__deferred_assoc_state_i32_d511_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __deferred_assoc_state_i32_d511_vtable {
            destroy: __deferred_assoc_state_i32_d511_VTABLE_0,
            delete: __deferred_assoc_state_i32_d511_VTABLE_1,
            __on_zero_shared: __deferred_assoc_state_i32_d511_VTABLE_2,
            __execute: __deferred_assoc_state_i32_d511_VTABLE_3,
        },
    },));

impl __deferred_assoc_state_i32_d511 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assoc_state_i32::dtor(this as *mut __assoc_state_i32); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __f: *mut __async_func_fn_i32_FunctionRef_fn) {
        *(this as *mut __assoc_state_i32) = __assoc_state_i32::new();
        (*this).base.base.vptr = &raw const __deferred_assoc_state_i32_d511_VTABLE.0.0.slots as *const rt::Table;
        (*this).__func_ = __async_func_fn_i32_FunctionRef_fn::new(__f);
        __assoc_sub_state::__set_deferred(this as *mut __assoc_sub_state);
    }

    pub unsafe fn __execute(this: *mut Self) {
        __assoc_state_i32::set_value_i32(
            this as *mut __assoc_state_i32,
            &mut __async_func_fn_i32_FunctionRef_fn::call(&raw mut (*this).__func_),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_assoc_state_i32_bc60 {
    pub base: __assoc_state_i32,
    pub __func_: __async_func_fn_i32_FunctionRef_fn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_assoc_state_i32_bc60_vtable {
    pub destroy: unsafe extern "C" fn(*mut __async_assoc_state_i32_bc60),
    pub delete: unsafe extern "C" fn(*mut __async_assoc_state_i32_bc60),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __async_assoc_state_i32_bc60),
    pub __execute: unsafe extern "C" fn(*mut __async_assoc_state_i32_bc60),
}

unsafe extern "C" fn __async_assoc_state_i32_bc60_VTABLE_0(p0: *mut __async_assoc_state_i32_bc60) {
    __async_assoc_state_i32_bc60::dtor(p0)
}
unsafe extern "C" fn __async_assoc_state_i32_bc60_VTABLE_1(p0: *mut __async_assoc_state_i32_bc60) {
    __async_assoc_state_i32_bc60::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __async_assoc_state_i32_bc60_VTABLE_2(p0: *mut __async_assoc_state_i32_bc60) {
    __async_assoc_state_i32_bc60::__on_zero_shared(p0)
}
unsafe extern "C" fn __async_assoc_state_i32_bc60_VTABLE_3(p0: *mut __async_assoc_state_i32_bc60) {
    __async_assoc_state_i32_bc60::__execute(p0)
}
pub static __async_assoc_state_i32_bc60_VTABLE: rt::Const<(rt::VTable<__async_assoc_state_i32_bc60_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __async_assoc_state_i32_bc60_vtable {
            destroy: __async_assoc_state_i32_bc60_VTABLE_0,
            delete: __async_assoc_state_i32_bc60_VTABLE_1,
            __on_zero_shared: __async_assoc_state_i32_bc60_VTABLE_2,
            __execute: __async_assoc_state_i32_bc60_VTABLE_3,
        },
    },));

impl __async_assoc_state_i32_bc60 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assoc_state_i32::dtor(this as *mut __assoc_state_i32); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __f: *mut __async_func_fn_i32_FunctionRef_fn) {
        *(this as *mut __assoc_state_i32) = __assoc_state_i32::new();
        (*this).base.base.vptr = &raw const __async_assoc_state_i32_bc60_VTABLE.0.0.slots as *const rt::Table;
        (*this).__func_ = __async_func_fn_i32_FunctionRef_fn::new(__f);
    }

    pub unsafe fn __execute_by_pointer(p0: *mut Self) {
        ((**(p0 as *const *const __async_assoc_state_i32_bc60_vtable)).__execute)(p0)
    }

    pub unsafe fn __execute(this: *mut Self) {
        __assoc_state_i32::set_value_i32(
            this as *mut __assoc_state_i32,
            &mut __async_func_fn_i32_FunctionRef_fn::call(&raw mut (*this).__func_),
        );
    }

    pub unsafe fn __on_zero_shared(this: *mut Self) {
        wait(this as *mut __assoc_sub_state);
        __assoc_state_i32::__on_zero_shared(this as *mut __assoc_state_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct future_i32 {
    pub __state_: *mut __assoc_state_i32,
}

impl rt::Destroy for future_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut future_i32) { future_i32::dtor(this) }
}

impl future_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __state_: std::ptr::null_mut::<__assoc_state_i32>() } }

    pub unsafe fn new___assoc_state_i32_ptr(__state: *mut __assoc_state_i32) -> Self {
        let this = Self { __state_: __state };
        __assoc_sub_state::__attach_future(this.__state_ as *mut __assoc_sub_state);
        this
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__state_.is_null() {
            __shared_count::__release_shared((*this).__state_ as *mut __shared_count);
        }
    }

    /// retrieving the value
    pub unsafe fn get(this: *mut Self) -> i32 {
        let _guard = rt::scoped(__Cr_unique_ptr_3dab3::<__shared_count, __release_shared_count>::new_165(
            (*this).__state_ as *mut __shared_count,
        ));
        let s = (*this).__state_;
        (*this).__state_ = std::ptr::null_mut::<__assoc_state_i32>();
        __assoc_state_i32::move_(s)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __release_shared_count {
    pub _empty: u8,
}

impl __release_shared_count {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __shared_count) { __shared_count::__release_shared(__p); }
}

pub unsafe fn __make_deferred_assoc_state_i32_f110(ret: *mut future_i32, __f: *mut __async_func_fn_i32_FunctionRef_fn) {
    let p_1 = rt::operator_new(size_of::<__deferred_assoc_state_i32_d511>()) as *mut __deferred_assoc_state_i32_d511;
    __deferred_assoc_state_i32_d511::ctor(p_1, __f);
    let mut h = __Cr_unique_ptr_3dab3::<__deferred_assoc_state_i32_d511, __release_shared_count>::new_165(p_1);
    let _h = rt::guard(&raw mut h);
    *ret = future_i32::new___assoc_state_i32_ptr(h.get() as *mut __assoc_state_i32);
}

pub unsafe fn __make_async_assoc_state_i32_3d77(ret: *mut future_i32, __f: *mut __async_func_fn_i32_FunctionRef_fn) {
    let p_1 = rt::operator_new(size_of::<__async_assoc_state_i32_bc60>()) as *mut __async_assoc_state_i32_bc60;
    __async_assoc_state_i32_bc60::ctor(p_1, __f);
    let mut h = __Cr_unique_ptr_3dab3::<__async_assoc_state_i32_bc60, __release_shared_count>::new_165(p_1);
    let _h = rt::guard(&raw mut h);
    let mut guard = rt::room!(__exception_guard_noexceptions<__make_async_assoc_state_i32_3d77_Lambda>);
    __Cr___make_exception_guard_T_135_366b1::<__make_async_assoc_state_i32_3d77_Lambda>(
        &raw mut guard,
        __make_async_assoc_state_i32_3d77_Lambda { __h: &raw mut h },
    );
    {
        let mut t_3 = rt::room!(rt::MemberFn);
        let mut t_4 = rt::room!(*mut __async_assoc_state_i32_bc60);
        rt::temp!(t_2, thread);
        thread::ctor_member_12bd(
            t_2.p(),
            {
                t_3 = rt::MemberFn::new(
                    __async_assoc_state_i32_bc60::__execute_by_pointer as unsafe fn(*mut __async_assoc_state_i32_bc60),
                );
                &raw mut t_3
            },
            {
                t_4 = h.get();
                &raw mut t_4
            },
        );
        detach(t_2.live());
    }
    __exception_guard_noexceptions::<__make_async_assoc_state_i32_3d77_Lambda>::__complete(&raw mut guard);
    *ret = future_i32::new___assoc_state_i32_ptr(h.get() as *mut __assoc_state_i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __make_async_assoc_state_i32_3d77_Lambda {
    pub __h: *mut __Cr_unique_ptr_3dab3<__async_assoc_state_i32_bc60, __release_shared_count>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_func_fn_i32_FunctionRef_fn {
    pub __f_: tuple_fn_i32_FunctionRef_fn,
}

impl __async_func_fn_i32_FunctionRef_fn {
    #[inline]
    pub unsafe fn new_fn_i32_ref_FunctionRef_fn_ref(
        __g: Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
        __bargs: i32,
        __bargs_3: FunctionRef<unsafe fn(usize) -> bool>,
    ) -> Self {
        Self { __f_: tuple_fn_i32_FunctionRef_fn::new_fn_i32_ref_FunctionRef_fn_ref_0(__g, __bargs, __bargs_3) }
    }

    #[inline]
    pub unsafe fn new(__f: *mut Self) -> Self { Self { __f_: (*__f).__f_ } }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> i32 {
        __async_func_fn_i32_FunctionRef_fn_call_Lambda::call_0_1_2(
            &__async_func_fn_i32_FunctionRef_fn_call_Lambda { this_: this },
            __integer_sequence_usize_0_1_2 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_func_fn_i32_FunctionRef_fn_call_Lambda {
    pub this_: *mut __async_func_fn_i32_FunctionRef_fn,
}

impl __async_func_fn_i32_FunctionRef_fn_call_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2(this: *const Self, p1: __integer_sequence_usize_0_1_2) -> i32 {
        __Cr___invoke_fn_ref_T_T_88_e6805::<i32, FunctionRef<unsafe fn(usize) -> bool>, i32>(
            *get_0_fn_i32_FunctionRef_fn(&raw mut (*(*this).this_).__f_),
            *get_1_fn_i32_FunctionRef_fn(&raw mut (*(*this).this_).__f_),
            *get_2_fn_i32_FunctionRef_fn(&raw mut (*(*this).this_).__f_),
        )
    }
}

#[inline]
pub unsafe fn __does_policy_contain(__policy: launch, __value: launch) -> bool { (__policy & __value) != 0 }

pub unsafe fn async__fn_i32_ref_FunctionRef_fn_ref(
    ret: *mut future_i32,
    __policy: launch,
    __f: *mut Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
    __args: *mut i32,
    __args_4: *mut FunctionRef<unsafe fn(usize) -> bool>,
) {
    if __does_policy_contain(__policy, launch_::async_) {
        __make_async_assoc_state_i32_3d77(
            ret,
            &mut __async_func_fn_i32_FunctionRef_fn::new_fn_i32_ref_FunctionRef_fn_ref(*__f, *__args, *__args_4),
        );
        return;
    }
    if __does_policy_contain(__policy, launch_::deferred) {
        __make_deferred_assoc_state_i32_f110(
            ret,
            &mut __async_func_fn_i32_FunctionRef_fn::new_fn_i32_ref_FunctionRef_fn_ref(*__f, *__args, *__args_4),
        );
        return;
    }
    *ret = future_i32::new();
}
