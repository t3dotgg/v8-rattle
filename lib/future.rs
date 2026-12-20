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
    __assoc_sub_state_vtable, __execute, __libcpp_verbose_abort_2, __sub_wait, construct_copy_exception_ptr,
    destroy_36, destroy_38, destroy_41, detach, notify_all, rethrow_exception, wait,
};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::condition_variable::condition_variable;
use crate::lib::exception::{exception_ptr, ne};
use crate::lib::memory::{__shared_count, unique_ptr};
use crate::lib::mutex::mutex;
use crate::lib::thread::thread;
use crate::lib::tuple::{TupleI32Fn, get_0_3, get_1_2, get_2_2};
use crate::lib::type_traits::__invoke_14;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use crate::src::bigint::bigint::Call;
use crate::src::copies::lib::utility::IntegerSequence0_1_2;
use crate::test_::common::copies::lib::mutex::{lock_guard, unique_lock};
use rt::offset_of;

/// enum class future_errc
pub type future_errc = i32;
pub mod future_errc_ {
    pub const FUTURE_ALREADY_RETRIEVED: i32 = 1;
    pub const PROMISE_ALREADY_SATISFIED: i32 = 2;
    pub const NO_STATE: i32 = 3;
    pub const BROKEN_PROMISE: i32 = 4;
}

/// enum class launch
pub type launch = i32;
pub mod launch_ {
    pub const ASYNC: i32 = 1;
    pub const DEFERRED: i32 = 2;
    pub const ANY: i32 = ASYNC | DEFERRED;
}

/// Declared above std::future_error
#[inline]
pub unsafe fn __throw_future_error(__ev: future_errc) -> ! {
    __libcpp_verbose_abort_2(c"future_error was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assoc_sub_state {
    pub base: __shared_count,
    pub __exception: exception_ptr,
    pub __mut: mutex,
    pub __cv: condition_variable,
    pub __state: u32,
}

impl __assoc_sub_state {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = (__assoc_sub_state_vtable.p() as *const usize).add(2) as *const rt::Table;
        destroy_36(&raw mut (*this).__cv);
        destroy_38(&raw mut (*this).__exception);
        destroy_41(this as *mut __shared_count);
    }
}

pub type AssocSubStateEnum = u32;
impl __assoc_sub_state {
    pub const CONSTRUCTED: AssocSubStateEnum = 1;
    pub const FUTURE_ATTACHED: AssocSubStateEnum = 2;
    pub const READY: AssocSubStateEnum = 4;
    pub const DEFERRED: AssocSubStateEnum = 8;

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: __shared_count::new(0),
            __exception: exception_ptr::new(),
            __mut: mutex::new(),
            __cv: condition_variable::new(),
            __state: 0,
        };
        this.base.vptr = (__assoc_sub_state_vtable.p() as *const usize).add(2) as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __has_value(this: *const Self) -> bool {
        ((*this).__state & Self::CONSTRUCTED) != 0
            || ne(
                &raw const (*this).__exception,
                &rt::scoped(exception_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            )
    }

    #[inline]
    pub unsafe fn __attach_future(this: *mut Self) {
        rt::object!(lk = lock_guard::construct(&raw mut (*this).__mut));
        let has_future_attached = ((*this).__state & Self::FUTURE_ATTACHED) != 0;
        if has_future_attached {
            __throw_future_error(future_errc_::FUTURE_ALREADY_RETRIEVED);
        }
        __shared_count::__add_shared(this as *mut __shared_count);
        (*this).__state |= Self::FUTURE_ATTACHED;
    }

    #[inline]
    pub unsafe fn __set_deferred(this: *mut Self) { (*this).__state |= Self::DEFERRED; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assoc_state {
    pub base: __shared_count,
    pub __exception: exception_ptr,
    pub __mut: mutex,
    pub __cv: condition_variable,
    pub __state: u32,
    pub __value: rt::Room<i32>,
}

impl __assoc_state {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: rt::zeroed!(__shared_count),
            __exception: rt::zeroed!(exception_ptr),
            __mut: rt::zeroed!(mutex),
            __cv: rt::zeroed!(condition_variable),
            __state: 0,
            __value: rt::zeroed!(rt::Room<i32>),
        };
        let made = __assoc_sub_state::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__assoc_sub_state, __state) + size_of::<u32>(),
        );
        this.base.vptr = &raw const ASSOC_STATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __assoc_sub_state::destroy(this as *mut __assoc_sub_state); }

    pub unsafe fn __on_zero_shared(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const AssocStateVtable)).delete)(this);
        }
    }

    pub unsafe fn set_value(this: *mut Self, __arg: *mut i32) {
        let _lk = rt::scoped(unique_lock::new(&raw mut (*this).__mut));
        if __assoc_sub_state::__has_value(this as *const __assoc_sub_state) {
            __throw_future_error(future_errc_::PROMISE_ALREADY_SATISFIED);
        }
        rt::new_at(&raw mut (*this).__value as *mut i32, *__arg);
        (*this).__state |= __assoc_sub_state::CONSTRUCTED | __assoc_sub_state::READY;
        notify_all(&raw mut (*this).__cv);
    }

    pub unsafe fn move_(this: *mut Self) -> i32 {
        rt::scoped!(unique_lock, lk = unique_lock::new(&raw mut (*this).__mut));
        __sub_wait(this as *mut __assoc_sub_state, &raw mut lk);
        if ne(
            &raw const (*this).__exception,
            &rt::scoped(exception_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        ) {
            {
                rt::temp!(t, exception_ptr);
                construct_copy_exception_ptr(t.p(), &raw const (*this).__exception);
                rethrow_exception(t.live())
            }
        }
        *(&raw mut (*this).__value as *mut i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssocStateVtable {
    pub destroy: unsafe extern "C" fn(*mut __assoc_state),
    pub delete: unsafe extern "C" fn(*mut __assoc_state),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __assoc_state),
    pub __execute: unsafe extern "C" fn(*mut __assoc_state),
}

unsafe extern "C" fn assoc_state_vtable_destroy(p0: *mut __assoc_state) { __assoc_state::destroy(p0) }
unsafe extern "C" fn assoc_state_vtable_delete(p0: *mut __assoc_state) {
    __assoc_state::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn assoc_state_vtable___on_zero_shared(p0: *mut __assoc_state) { __assoc_state::__on_zero_shared(p0) }
unsafe extern "C" fn assoc_state_vtable___execute(p0: *mut __assoc_state) { __execute(p0 as *mut __assoc_sub_state) }
pub static ASSOC_STATE_VTABLE: rt::Const<(rt::VTable<AssocStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssocStateVtable {
        destroy: assoc_state_vtable_destroy,
        delete: assoc_state_vtable_delete,
        __on_zero_shared: assoc_state_vtable___on_zero_shared,
        __execute: assoc_state_vtable___execute,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deferred_assoc_state {
    pub base: __assoc_state,
    pub __func: __async_func,
}

impl __deferred_assoc_state {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __assoc_state::destroy(this as *mut __assoc_state); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __f: *mut __async_func) {
        *(this as *mut __assoc_state) = __assoc_state::new();
        (*this).base.base.vptr = &raw const DEFERRED_ASSOC_STATE_VTABLE.0.0.slots as *const rt::Table;
        (*this).__func = __async_func::new_move(__f);
        __assoc_sub_state::__set_deferred(this as *mut __assoc_sub_state);
    }

    pub unsafe fn __execute(this: *mut Self) {
        __assoc_state::set_value(this as *mut __assoc_state, &mut __async_func::call(&raw mut (*this).__func));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredAssocStateVtable {
    pub destroy: unsafe extern "C" fn(*mut __deferred_assoc_state),
    pub delete: unsafe extern "C" fn(*mut __deferred_assoc_state),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __deferred_assoc_state),
    pub __execute: unsafe extern "C" fn(*mut __deferred_assoc_state),
}

unsafe extern "C" fn deferred_assoc_state_vtable_destroy(p0: *mut __deferred_assoc_state) {
    __deferred_assoc_state::destroy(p0)
}
unsafe extern "C" fn deferred_assoc_state_vtable_delete(p0: *mut __deferred_assoc_state) {
    __deferred_assoc_state::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn deferred_assoc_state_vtable___on_zero_shared(p0: *mut __deferred_assoc_state) {
    __assoc_state::__on_zero_shared(p0 as *mut __assoc_state)
}
unsafe extern "C" fn deferred_assoc_state_vtable___execute(p0: *mut __deferred_assoc_state) {
    __deferred_assoc_state::__execute(p0)
}
pub static DEFERRED_ASSOC_STATE_VTABLE: rt::Const<(rt::VTable<DeferredAssocStateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeferredAssocStateVtable {
            destroy: deferred_assoc_state_vtable_destroy,
            delete: deferred_assoc_state_vtable_delete,
            __on_zero_shared: deferred_assoc_state_vtable___on_zero_shared,
            __execute: deferred_assoc_state_vtable___execute,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_assoc_state {
    pub base: __assoc_state,
    pub __func: __async_func,
}

impl __async_assoc_state {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __assoc_state::destroy(this as *mut __assoc_state); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __f: *mut __async_func) {
        *(this as *mut __assoc_state) = __assoc_state::new();
        (*this).base.base.vptr = &raw const ASYNC_ASSOC_STATE_VTABLE.0.0.slots as *const rt::Table;
        (*this).__func = __async_func::new_move(__f);
    }

    pub unsafe fn __execute_by_pointer(p0: *mut Self) {
        ((**(p0 as *const *const AsyncAssocStateVtable)).__execute)(p0)
    }

    pub unsafe fn __execute(this: *mut Self) {
        __assoc_state::set_value(this as *mut __assoc_state, &mut __async_func::call(&raw mut (*this).__func));
    }

    pub unsafe fn __on_zero_shared(this: *mut Self) {
        wait(this as *mut __assoc_sub_state);
        __assoc_state::__on_zero_shared(this as *mut __assoc_state);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncAssocStateVtable {
    pub destroy: unsafe extern "C" fn(*mut __async_assoc_state),
    pub delete: unsafe extern "C" fn(*mut __async_assoc_state),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __async_assoc_state),
    pub __execute: unsafe extern "C" fn(*mut __async_assoc_state),
}

unsafe extern "C" fn async_assoc_state_vtable_destroy(p0: *mut __async_assoc_state) { __async_assoc_state::destroy(p0) }
unsafe extern "C" fn async_assoc_state_vtable_delete(p0: *mut __async_assoc_state) {
    __async_assoc_state::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn async_assoc_state_vtable___on_zero_shared(p0: *mut __async_assoc_state) {
    __async_assoc_state::__on_zero_shared(p0)
}
unsafe extern "C" fn async_assoc_state_vtable___execute(p0: *mut __async_assoc_state) {
    __async_assoc_state::__execute(p0)
}
pub static ASYNC_ASSOC_STATE_VTABLE: rt::Const<(rt::VTable<AsyncAssocStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsyncAssocStateVtable {
        destroy: async_assoc_state_vtable_destroy,
        delete: async_assoc_state_vtable_delete,
        __on_zero_shared: async_assoc_state_vtable___on_zero_shared,
        __execute: async_assoc_state_vtable___execute,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct future {
    pub __state: *mut __assoc_state,
}

impl future {
    #[inline]
    pub unsafe fn new() -> Self { Self { __state: std::ptr::null_mut::<__assoc_state>() } }

    pub unsafe fn with_state(__state: *mut __assoc_state) -> Self {
        let this = Self { __state };
        __assoc_sub_state::__attach_future(this.__state as *mut __assoc_sub_state);
        this
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).__state.is_null() {
            __shared_count::__release_shared((*this).__state as *mut __shared_count);
        }
    }

    /// retrieving the value
    pub unsafe fn get(this: *mut Self) -> i32 {
        let _guard = rt::scoped(unique_ptr::<__shared_count, __release_shared_count>::with_p(
            (*this).__state as *mut __shared_count,
        ));
        let s = (*this).__state;
        (*this).__state = std::ptr::null_mut::<__assoc_state>();
        __assoc_state::move_(s)
    }
}

impl rt::Destroy for future {
    #[inline(always)]
    unsafe fn destroy(this: *mut future) { future::destroy(this) }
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

impl Call<__shared_count> for __release_shared_count {
    #[inline(always)]
    unsafe fn call(this: *mut Self, __p: *mut __shared_count) { __release_shared_count::call(this, __p) }
}

pub unsafe fn __make_deferred_assoc_state(ret: *mut future, __f: *mut __async_func) {
    let p = rt::operator_new(size_of::<__deferred_assoc_state>()) as *mut __deferred_assoc_state;
    __deferred_assoc_state::construct(p, __f);
    rt::scoped!(unique_ptr<__deferred_assoc_state, __release_shared_count>, h = unique_ptr::<__deferred_assoc_state, __release_shared_count>::with_p(p));
    *ret = future::with_state(h.get() as *mut __assoc_state);
}

pub unsafe fn __make_async_assoc_state(ret: *mut future, __f: *mut __async_func) {
    let p = rt::operator_new(size_of::<__async_assoc_state>()) as *mut __async_assoc_state;
    __async_assoc_state::construct(p, __f);
    rt::scoped!(unique_ptr<__async_assoc_state, __release_shared_count>, h = unique_ptr::<__async_assoc_state, __release_shared_count>::with_p(p));
    let mut guard = rt::room!(__exception_guard_noexceptions<MakeAsyncAssocStateClosure>);
    __make_exception_guard::<__exception_guard_noexceptions<MakeAsyncAssocStateClosure>, MakeAsyncAssocStateClosure>(
        &raw mut guard,
        MakeAsyncAssocStateClosure { __h: &raw mut h },
    );
    {
        let mut t = rt::room!(rt::MemberFn);
        let mut t_3 = rt::room!(*mut __async_assoc_state);
        rt::temp!(t_2, thread);
        thread::construct_member(
            t_2.p(),
            {
                t = rt::MemberFn::new(__async_assoc_state::__execute_by_pointer as unsafe fn(*mut __async_assoc_state));
                &raw mut t
            },
            {
                t_3 = h.get();
                &raw mut t_3
            },
        );
        detach(t_2.live());
    }
    __exception_guard_noexceptions::<MakeAsyncAssocStateClosure>::__complete(&raw mut guard);
    *ret = future::with_state(h.get() as *mut __assoc_state);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeAsyncAssocStateClosure {
    pub __h: *mut unique_ptr<__async_assoc_state, __release_shared_count>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __async_func {
    pub __f: TupleI32Fn,
}

impl __async_func {
    #[inline]
    pub unsafe fn new(
        __g: Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
        __bargs: i32,
        __bargs_3: FunctionRef<unsafe fn(usize) -> bool>,
    ) -> Self {
        Self { __f: TupleI32Fn::with_u(__g, __bargs, __bargs_3) }
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self { Self { __f: (*__f).__f } }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> i32 {
        AsyncFuncCallClosure::call(&AsyncFuncCallClosure { this_: this }, IntegerSequence0_1_2 { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFuncCallClosure {
    pub this_: *mut __async_func,
}

impl AsyncFuncCallClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: IntegerSequence0_1_2) -> i32 {
        __invoke_14::<i32, FunctionRef<unsafe fn(usize) -> bool>, i32>(
            *get_0_3::<
                Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
                i32,
                FunctionRef<unsafe fn(usize) -> bool>,
            >(&raw mut (*(*this).this_).__f),
            *get_1_2::<
                Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
                i32,
                FunctionRef<unsafe fn(usize) -> bool>,
            >(&raw mut (*(*this).this_).__f),
            *get_2_2::<
                Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
                i32,
                FunctionRef<unsafe fn(usize) -> bool>,
            >(&raw mut (*(*this).this_).__f),
        )
    }
}

#[inline]
pub unsafe fn __does_policy_contain(__policy: launch, __value: launch) -> bool { (__policy & __value) != 0 }

pub unsafe fn async_(
    ret: *mut future,
    __policy: launch,
    __f: *mut Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
    __args: *mut i32,
    __args_4: *mut FunctionRef<unsafe fn(usize) -> bool>,
) {
    if __does_policy_contain(__policy, launch_::ASYNC) {
        __make_async_assoc_state(ret, &mut __async_func::new(*__f, *__args, *__args_4));
        return;
    }
    if __does_policy_contain(__policy, launch_::DEFERRED) {
        __make_deferred_assoc_state(ret, &mut __async_func::new(*__f, *__args, *__args_4));
        return;
    }
    *ret = future::new();
}
